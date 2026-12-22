//! `zenctl watch` (#612, FJ5): a zk2 subscription through a contract.
//!
//! Named `subscribe` here because `cmd/watch.rs` is the `--watch` flag's
//! re-render loop on the listing verbs (its ticks are the `watch` report
//! family), a different thing: that re-renders one report on an interval,
//! this streams samples as they arrive. The verb's rows are tagged
//! `sample`, `discarded`, `lagged` and `summary`, and no envelope leads
//! them — a stream has none (`crate::render`).
//!
//! The subscription is the runtime's (`Consumer::for_tool`, via
//! `zenkey_fleet::watch_resource`): it resolves at once, without presence
//! (spec §3.2 R1, R5), and discards a sample put on a wildcard key (R6),
//! which this verb counts and reports apart from what it lagged behind and
//! from a sample whose key resolved to no member of the resource
//! (`unresolved`, #671). Each sample carries its payload's conformance to
//! the declared type and, when it differs, the QoS it rode against the
//! resource's (spec §2.4, #612 FJ8b). A sample the runtime refuses as
//! undecodable, a refused envelope or a packed record its layout refuses
//! (core §7.5, §7.6), is a row too, its refusal named, and counted among
//! the nonconforming: never dropped silently (observer §7.3).
//! It ends at `--count` samples, after `--for` seconds, or on ctrl-c, and
//! exits 0 when a sample arrived, a refused one included, 2 when none did:
//! silence is never a verdict (O5). A heartbeat's confirmation is no
//! sample, so a quiet collection exits 2 however often it was confirmed.

use std::time::Instant;

use anyhow::Result;
use zenkey_fleet::ResolvedTarget;
use zenkey_fleet::report::{WatchEnd, WatchSummary};
use zenkey_model::authoring::Kind;

use crate::bus::Deployment;
use crate::cmd::zk2;
use crate::exit::unaskable;
use crate::render::{Mode, Sink};

/// `watch <address> <iface>[@fp] <resource> [--for S] [--count N]`.
pub async fn run(cli: crate::cli::WatchArgs) -> Result<()> {
    let dep = Deployment::resolve(&cli.ns)?;
    // #990 V8: across a face's policy, the face's transport and timeout,
    // and where it repairs no lost frame each subscriber declared again.
    let dep = zk2::across(
        dep,
        cli.face.face_policy.as_deref(),
        cli.face.face.as_deref(),
    )?;
    let contracts = zk2::load_contracts(&cli.contracts)?;
    if cli.face.across_face {
        zk2::held_across(&contracts, &cli.target)?;
    }
    // Core §8.6: the catalogs given, the deployment's word for the epoch,
    // and the catalog a date names (the tooling guide's O8).
    let catalogs = zk2::load_catalogs(&cli.contracts)?;
    let epoch = catalogs.dating(zenkey_fleet::CatalogStated::Unread);
    let target = ResolvedTarget::parse(&cli.address)?;
    let values = zk2::bindings(&cli.params);
    let window = cli
        .for_secs
        .map(|s| super::positive_secs("--for", s))
        .transpose()?;
    if cli.count == Some(0) {
        return Err(unaskable!(
            "--count is a stop bound and must be at least 1; leave it out to run until \
             interrupted"
        ));
    }

    let mut session = None;
    let revision =
        zk2::revision_at(&dep, &contracts, &cli.target, Some(&target), &mut session).await?;
    let r = zenkey_fleet::resolve_resource(
        &revision,
        &cli.resource,
        &[Kind::Stream, Kind::State, Kind::Event],
    )?;
    zenkey_fleet::check_values(r, &values)?;
    zk2::say_wait_across(&dep, cli.face.across_face, true);
    let session = match session {
        Some(s) => s,
        None => dep.session().await?,
    };
    // #1146: every read the subscription makes waits --timeout, at least
    // the face's reply timeout across one; and told the owner sits across
    // a face, it reads no descriptor, the catalogs given the deployment's
    // word. An owner heartbeat's groups are read through them (core §8.6).
    let reads = zenkey_fleet::WatchReads {
        far: dep.far(),
        across_face: cli.face.across_face,
        timeout: Some(dep.timeout()),
        clock_unknown: cli.clock_unknown,
    };
    let mut watch = zenkey_fleet::watch_resource_across(
        &session, &revision, &target, r, &values, epoch, reads, &catalogs,
    )
    .await?;

    let mode = Mode::of(dep.format());
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let mut sink = Sink::with_color(
        &mut out,
        &mut err,
        dep.format(),
        crate::render::term_width(),
        dep.color(),
    );
    if !mode.machine() {
        eprintln!(
            "watching {} (ctrl-c to stop)",
            watch.selectors().join(" + ")
        );
    }

    let started = Instant::now();
    let deadline = window.map(|w| tokio::time::Instant::now() + w);
    let mut tick = tokio::time::interval(std::time::Duration::from_millis(250));
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);
    let (mut received, mut discarded, mut lagged, mut unresolved) = (0u64, 0u64, 0u64, 0u64);
    let (mut qos_mismatched, mut nonconforming) = (0u64, 0u64);
    let (mut heartbeats, mut heartbeats_lost, mut heartbeats_diverged) = (0u64, 0u64, 0u64);
    let mut confirmations = watch.take_confirmations();
    let ended = loop {
        tokio::select! {
            next = watch.next() => {
                let Some(sample) = next else { break WatchEnd::Interrupted };
                received += 1;
                if sample.qos_mismatch.is_some() {
                    qos_mismatched += 1;
                }
                if let zenkey_fleet::report::WatchEvent::Put { conformance, .. } = &sample.event
                    && conformance.is_violation()
                {
                    nonconforming += 1;
                }
                sink.row("sample", serde_json::to_value(&sample)?)?;
                for line in crate::render::sample_lines(&sample) {
                    sink.line(line)?;
                }
                sink.flush()?;
                if cli.count.is_some_and(|n| received >= n) {
                    break WatchEnd::Count;
                }
            }
            next = async {
                match confirmations.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                // A heartbeat the view read (#978's F2; #990 V6): a row of
                // its own, never a sample, its loss and divergence counted.
                match next {
                    Some(c) => {
                        heartbeats += 1;
                        heartbeats_lost += u64::from(c.lost);
                        heartbeats_diverged += u64::from(c.diverged);
                        sink.row("confirmation", serde_json::to_value(&c)?)?;
                        for line in crate::render::confirmation_lines(&c) {
                            sink.line(line)?;
                        }
                        sink.flush()?;
                    }
                    None => confirmations = None,
                }
            }
            () = async {
                match deadline {
                    Some(d) => tokio::time::sleep_until(d).await,
                    None => std::future::pending().await,
                }
            } => break WatchEnd::Window,
            _ = &mut ctrl_c => break WatchEnd::Interrupted,
            _ = tick.tick() => {
                counts(&mut sink, &watch, &mut discarded, &mut lagged, &mut unresolved)?;
            }
        }
    };
    counts(
        &mut sink,
        &watch,
        &mut discarded,
        &mut lagged,
        &mut unresolved,
    )?;
    let summary = WatchSummary {
        address: target.address.clone(),
        iface: revision.iface().to_string(),
        fingerprint: revision.fingerprint().to_string(),
        resource: format!("{}/{}", r.token, r.template),
        selectors: watch.selectors().to_vec(),
        received,
        discarded,
        unresolved,
        qos_mismatched,
        nonconforming,
        lagged,
        heartbeats,
        heartbeats_lost,
        heartbeats_diverged,
        late: watch.late(),
        read_untrusted: watch.read_untrusted(),
        elapsed_s: started.elapsed().as_secs_f64(),
        ended,
    };
    sink.row("summary", serde_json::to_value(&summary)?)?;
    sink.flush()?;
    if !mode.machine() {
        for line in crate::render::summary_lines(&summary) {
            eprintln!("{line}");
        }
    }
    if let Some(line) = unheard_owner_heartbeats(
        catalogs.is_empty(),
        watch.subscription().followed_class(),
        heartbeats,
    ) {
        eprintln!("{line}");
    }
    if received == 0 {
        std::process::exit(crate::exit::NO_VERDICT);
    }
    Ok(())
}

/// What a watch given no catalog says of a collection no heartbeat
/// confirmed in its window (`freshness.v2` §2.5, §5; observer §7.5): it
/// declared no owner heartbeat key, since it could read no group, so it
/// cannot tell an owner that confirms by owner heartbeats from one that
/// confirms nothing. One line, on stderr in every format: the summary's
/// `"heartbeats":0` is then silence, never a verdict (observer §2).
/// `None` where it was given a catalog, follows no collection (`class`),
/// or read a heartbeat: an owner sends one form, never both.
fn unheard_owner_heartbeats(
    no_catalog: bool,
    class: Option<zenkey_model::heartbeat::Class>,
    heartbeats: u64,
) -> Option<String> {
    let class = class.filter(|_| no_catalog && heartbeats == 0)?;
    Some(format!(
        "-- no heartbeat read, and no catalog given (--catalog): the owner heartbeat key \
         of the `{}` class was not subscribed, so an owner that confirms by owner \
         heartbeats is heard as one that confirms nothing; no finding about the owner \
         (freshness.v2 §2.5, §5) --",
        class.as_str()
    ))
}

/// Say when R6's discards, the unresolved count or the lag moved: a row for
/// a program, a line on stderr for a person.
fn counts(
    sink: &mut Sink<'_>,
    watch: &zenkey_fleet::Watch,
    discarded: &mut u64,
    lagged: &mut u64,
    unresolved: &mut u64,
) -> Result<()> {
    let u = watch.unresolved();
    if u > *unresolved {
        sink.row(
            "unresolved",
            serde_json::json!({ "unresolved": u - *unresolved }),
        )?;
        if !sink.machine() {
            eprintln!(
                "-- {} sample(s) on a key that resolved to no member of the resource \
                 (#671) --",
                u - *unresolved
            );
        }
        *unresolved = u;
    }
    let (d, l) = (watch.discarded(), watch.lagged());
    if d > *discarded {
        sink.row(
            "discarded",
            serde_json::json!({ "discarded": d - *discarded }),
        )?;
        if !sink.machine() {
            eprintln!(
                "-- {} sample(s) put on a wildcard key, discarded by rule (R6) --",
                d - *discarded
            );
        }
        *discarded = d;
    }
    if l > *lagged {
        sink.row("lagged", serde_json::json!({ "lagged": l - *lagged }))?;
        if !sink.machine() {
            eprintln!(
                "-- {} sample(s) dropped: this tool fell behind --",
                l - *lagged
            );
        }
        *lagged = l;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::unheard_owner_heartbeats;
    use zenkey_model::heartbeat::Class;

    /// `freshness.v2` §5: a tool that subscribed to no owner heartbeat key
    /// says so where it heard no heartbeat at all, and only there.
    #[test]
    fn a_watch_given_no_catalog_says_what_it_did_not_listen_to() {
        let line = unheard_owner_heartbeats(true, Some(Class::Host), 0).expect("a line");
        assert!(
            line.contains("no catalog given (--catalog)")
                && line.contains("`host` class")
                && line.contains("no finding about the owner"),
            "{line}"
        );
        assert!(!line.contains('\n'), "one line: {line}");
        assert!(
            unheard_owner_heartbeats(true, Some(Class::Link), 0)
                .is_some_and(|l| l.contains("`link` class"))
        );
        // Given a catalog it declared the key: silence there is its own.
        assert_eq!(unheard_owner_heartbeats(false, Some(Class::Host), 0), None);
        // A heartbeat read: the owner confirms by heartbeats, never both.
        assert_eq!(unheard_owner_heartbeats(true, Some(Class::Host), 3), None);
        // No collection followed: no heartbeat of either form confirms it.
        assert_eq!(unheard_owner_heartbeats(true, None, 0), None);
    }
}
