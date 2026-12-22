//! What a `link.v2` face carries in a day in which nothing happens (#1276):
//! its keep-alives, its frames, its heartbeats and the values put again to
//! say they still hold; and apart from them the most that events and other
//! streams may add. On a medium billed by the message it is the first figure
//! a deployer asks for.
//!
//! A tool's arithmetic, from v2 §2.16's rules and no rule of its own. Each
//! owner puts as often as it must and no more, and each figure is a ceiling
//! at that pace: the largest frame, a heartbeat with every member
//! live, no put sharing a batch with another, and a keep-alive wherever one
//! may race a batch.
//!
//! What crosses at a pace nothing states it names ([`Traffic::unstated`]).
//! What it cannot know, no plan does: the members a templated resource has
//! (it counts one), a caller's questions, and what the medium adds below
//! zenoh.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{
    ENVELOPE_BYTES, Face, KindToken, Owner, PutQos, Res, Transport, UNSTREAMED_PROTOCOLS, View,
    allowance, heartbeat_horizon, heartbeat_name, horizon, is_state, is_stream,
    owner_heartbeat_horizon, owner_heartbeat_longest, owner_heartbeat_name, res_name,
};

const DAY_MS: u64 = 86_400_000;

/// An idle day on one face, each way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Idle {
    /// From the near router to the far end.
    pub egress: Traffic,
    /// From the far end to the near router.
    pub ingress: Traffic,
}

/// An idle day in one direction.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Traffic {
    /// Keep-alives, frames, heartbeats and refreshes together. An owner's
    /// heartbeats are counted one for each interface.
    pub total: Load,
    /// What this end's keep-alives come to beside what else it sends (v2
    /// §2.16, "Data spares the keep-alives").
    pub keep_alives: Load,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<Source>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub heartbeats: Vec<Source>,
    /// An owner's one heartbeat for all its interfaces (v2 §2.9), which it
    /// sends in place of theirs where it runs so. Not in the total.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owner_heartbeats: Vec<Source>,
    /// Values put again though nothing changed: a state with a horizon of
    /// an interface no heartbeat covers, every half horizon
    /// (`freshness.v1` §2.4), and a stream with one, which its owner puts at
    /// least that often and the face slows to its `interval_s` (link.v1
    /// §2.8).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refreshes: Vec<Source>,
    /// The most events their declared rates allow (core §2.6). Nothing
    /// happens on an idle day, so they are not in the total.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Source>,
    /// The most of each stream with no horizon that the face lets through,
    /// one put in each `interval_s`. Whether its owner puts at all, no
    /// contract says, so they are not in the total.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub streams: Vec<Source>,
    /// What crosses at a pace nothing states, by name: a frame resource
    /// with no interval, and a stream the face does not slow.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unstated: Vec<String>,
}

/// Messages a day, and their bytes with what zenoh writes beside each.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Load {
    pub messages: u64,
    /// `None` where a type states no longest record.
    pub bytes: Option<u64>,
}

/// One owner's puts on one resource in a day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    /// `<system>/<service>`.
    pub service: String,
    /// Its name (link.v1 §0).
    pub resource: String,
    /// Its template has parameters: the load is one member's.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub each_member: bool,
    #[serde(flatten)]
    pub load: Load,
}

/// What [`idle`] reads of the plan under way.
pub(super) struct Ask<'a> {
    pub view: &'a View,
    pub services: &'a [Owner<'a>],
    pub implements: &'a BTreeMap<String, Vec<String>>,
    pub name: &'a str,
    pub face: &'a Face,
    pub transport: &'a Transport,
    pub crosses: &'a dyn Fn(&str, &Res) -> bool,
    /// Each listed interface with a heartbeat, and whether it crosses.
    pub heartbeats: &'a BTreeMap<String, bool>,
}

impl Ask<'_> {
    /// `messages` puts of at most `payload` bytes each.
    fn load(&self, messages: u64, payload: Option<u64>, qos: PutQos) -> Load {
        let beside = |p| allowance(p, qos, self.transport.sequence, &self.face.link_protocols);
        Load {
            messages,
            bytes: payload.map(|p| messages.saturating_mul(p.saturating_add(beside(p)))),
        }
    }

    /// The keep-alives of an end whose shortest cadence is `cadence_ms`: at
    /// most ⌊C/I⌋ in each gap of C, whether or not C is a multiple of I.
    fn keep_alives(&self, cadence_ms: Option<u64>) -> Load {
        let every = self.transport.keep_alive_interval_ms().max(1);
        let messages = match cadence_ms.map(|c| c.max(1)) {
            None => DAY_MS / every,
            Some(c) => (c / every).saturating_mul(DAY_MS.div_ceil(c)),
        };
        // A transport message of one byte, after a streamed link's length.
        let streamed =
            (self.face.link_protocols.iter()).any(|p| !UNSTREAMED_PROTOCOLS.contains(&p.as_str()));
        let each = if streamed { 3 } else { 1 };
        Load {
            messages,
            bytes: Some(messages * each),
        }
    }
}

/// A `link.v2` face's idle day.
pub(super) fn idle(ask: &Ask<'_>) -> Idle {
    let (mut egress, mut ingress) = (Traffic::default(), Traffic::default());
    let (mut out, mut back) = (Vec::new(), Vec::new());
    for s in ask.services {
        // An owner another face attaches, or lists behind its router, is on
        // the near side of this one.
        let (t, cadences) = if s.own_face() == Some(ask.name) {
            (&mut ingress, &mut back)
        } else {
            (&mut egress, &mut out)
        };
        owner(ask, s, t, cadences);
    }
    for (t, cadences) in [(&mut egress, &out), (&mut ingress, &back)] {
        t.keep_alives = ask.keep_alives(cadences.iter().copied().min());
        t.unstated.sort();
        t.unstated.dedup();
        t.total = std::iter::once(t.keep_alives)
            .chain((t.frames.iter().chain(&t.heartbeats).chain(&t.refreshes)).map(|s| s.load))
            .reduce(|a, b| Load {
                messages: a.messages.saturating_add(b.messages),
                bytes: a.bytes.zip(b.bytes).map(|(a, b)| a.saturating_add(b)),
            })
            .unwrap_or_default();
    }
    Idle { egress, ingress }
}

/// What the owner `s` puts on the face in a day.
fn owner(ask: &Ask<'_>, s: &Owner<'_>, t: &mut Traffic, cadences: &mut Vec<u64>) {
    let Some(ifaces) = ask.implements.get(s.key) else {
        return;
    };
    let source = |resource: String, each_member: bool, load: Load| Source {
        service: s.address.clone(),
        resource,
        each_member,
        load,
    };
    for iface in ifaces {
        let Some((resources, _)) = ask.view.get(iface) else {
            continue;
        };
        for r in resources.iter().filter(|r| (ask.crosses)(iface, r)) {
            let name = res_name(iface, r);
            let templated = r.template.has_params();
            if let Some(f) = r.frame {
                let listed = ask.face.frames.as_ref().and_then(|l| l.get(&name));
                match listed.map(|e| e.every_s * 1000).or(f.interval_ms) {
                    None => t.unstated.push(name),
                    Some(every) => {
                        cadences.push(every);
                        let a_day = DAY_MS.div_ceil(every.max(1));
                        let load = ask.load(a_day, f.largest_bytes, r.qos());
                        t.frames.push(source(name, templated, load));
                    }
                }
            } else if r.token == KindToken::Events
                && let Some(rate) = r.rate
            {
                let (most, within) = rate.limit();
                let periods = DAY_MS / u64::try_from(within.as_millis()).unwrap_or(DAY_MS).max(1);
                let load = ask.load(u64::from(most) * periods, r.longest_bytes, r.qos());
                t.events.push(source(name, templated, load));
            } else if is_stream(r.token) {
                // Its owner's side downsamples it; a device's own face and
                // a far owner's do not (v2 §2.8).
                let slowed = s.own_face() != Some(ask.name);
                match ask.face.interval_s.filter(|_| slowed) {
                    None => t.unstated.push(name),
                    Some(every_s) => {
                        let a_day = DAY_MS.div_ceil((every_s * 1000).max(1));
                        let load = ask.load(a_day, r.longest_bytes, r.qos());
                        let to = match horizon(r).ttl() {
                            Some(_) => &mut t.refreshes,
                            None => &mut t.streams,
                        };
                        to.push(source(name, templated, load));
                    }
                }
            } else if is_state(r.token)
                && !ask.heartbeats.contains_key(iface)
                && let Some(ttl) = horizon(r).ttl()
            {
                let a_day = DAY_MS.div_ceil((ttl.as_secs() * 500).max(1));
                let load = ask.load(a_day, r.longest_bytes, r.qos());
                t.refreshes.push(source(name, templated, load));
            }
        }
        // Its heartbeat at least every half horizon (`freshness.v2` §2.4).
        if ask.heartbeats.get(iface) == Some(&true)
            && let Some(ttl) = heartbeat_horizon(ask.view, iface)
        {
            let every = (ttl.as_secs() * 500).max(1);
            cadences.push(every);
            let load = ask.load(
                DAY_MS.div_ceil(every),
                Some(heartbeat_longest(resources)),
                PutQos::DATA_DROP,
            );
            t.heartbeats
                .push(source(heartbeat_name(iface), false, load));
        }
    }
    if ifaces.iter().any(|i| ask.heartbeats.get(i) == Some(&true))
        && let Some(ttl) = owner_heartbeat_horizon(ask.view, ask.heartbeats, ifaces)
    {
        let longest = owner_heartbeat_longest(ask.view, ask.heartbeats, ifaces);
        let load = ask.load(
            DAY_MS.div_ceil((ttl.as_secs() * 500).max(1)),
            longest.and_then(|b| u64::try_from(b).ok()),
            PutQos::DATA_DROP,
        );
        let name = owner_heartbeat_name(crate::heartbeat::Class::Link);
        t.owner_heartbeats.push(source(name, false, load));
    }
}

/// An interface's longest heartbeat, a put's payload in bytes (core §7.5,
/// form 6): the envelope, then the time, the map and each collection's
/// longest section.
fn heartbeat_longest(resources: &[Res]) -> u64 {
    let bits: u128 = resources
        .iter()
        .filter(|r| is_state(r.token) && horizon(r).ttl().is_some())
        .map(|r| {
            let members = r
                .template
                .has_params()
                .then(|| r.cardinality.unwrap_or(u64::from(u32::MAX)));
            1 + crate::heartbeat::longest_section_bits(members)
        })
        .sum::<u128>()
        + u128::from(crate::heartbeat::TIME_BITS);
    ENVELOPE_BYTES + u64::try_from(bits.div_ceil(8)).unwrap_or(u64::MAX - ENVELOPE_BYTES)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::{Deployment, FrameFacts, Res, Template, parse, plan};
    use super::*;

    const POLICY: &str = r#"
profile  = "link.v2"
system   = "lab"
services = ["radio"]
binding  = "zenoh-1.10.1"

[transport]
lease_ms             = 240000
keep_alive           = 4
wait_before_close_ms = 240000
sequence             = "16bit"
batch_bytes          = 222

[face.rf]
far              = "ground"
attach           = "client"
select           = { link_protocols = ["serial"] }
class            = "constrained"
expose           = "link"
frames           = { "pos.v1/fix" = { every_s = 100, keyframe_s = 590 } }
interval_s       = 60
max_outage_s     = 3600
link_bps         = 2400
loss_ppm         = 0
arq              = true
reply_timeout_ms = 15000
"#;

    fn res(path: &str, token: KindToken, annotations: serde_json::Value) -> Res {
        let annotations = serde_json::from_value(annotations).unwrap();
        let mut r = Res::new(Template::parse(path).unwrap(), token, annotations);
        r.packed = true;
        r.link_v2 = true;
        r
    }

    /// `pos.v1`: a frame, a state its heartbeat covers, an event and a
    /// stream.
    fn deployment(interval_ms: Option<u64>) -> Deployment {
        let mut fix = res("fix", KindToken::Stream, json!({"link.exposure": "link"}));
        fix.frame = Some(FrameFacts {
            interval_ms,
            largest_bytes: Some(100),
            keyframe_every: 10,
        });
        let mut mode = res(
            "mode",
            KindToken::State,
            json!({"link.exposure": "link", "freshness.ttl_s": 120}),
        );
        mode.longest_bytes = Some(9);
        let mut trip = res("trip", KindToken::Events, json!({"link.exposure": "link"}));
        trip.longest_bytes = Some(40);
        trip.rate = Some(crate::contract::Rate::Low);
        let mut rssi = res("rssi", KindToken::Stream, json!({"link.exposure": "link"}));
        rssi.longest_bytes = Some(12);
        Deployment {
            implements: [("radio".to_owned(), vec!["pos.v1".to_owned()])].into(),
            interfaces: [("pos.v1".to_owned(), vec![vec![fix, mode, trip, rssi]])].into(),
            heartbeats: ["pos.v1".to_owned()].into(),
            ..Deployment::default()
        }
    }

    fn day(policy: &str, interval_ms: Option<u64>) -> Idle {
        let read = parse(policy);
        let policy = read.policy.unwrap_or_else(|| panic!("{:?}", read.findings));
        let faces = plan(&policy, &deployment(interval_ms)).unwrap();
        faces.into_iter().next().unwrap().idle.unwrap()
    }

    fn load(messages: u64, each: u64) -> Load {
        Load {
            messages,
            bytes: Some(messages * each),
        }
    }

    /// Worked by hand. A put costs 7 bytes beside a payload below 128 on
    /// `serial`, whose frames carry a 16-bit sequence number and no length.
    #[test]
    fn an_idle_day_is_counted_each_way() {
        let idle = day(POLICY, Some(1000));
        let out = &idle.egress;
        // Its entry's 100 s, and not the contract's second.
        assert_eq!(out.frames.len(), 1);
        assert_eq!(out.frames[0].load, load(864, 100 + 7));
        assert_eq!(out.frames[0].service, "lab/radio");
        assert_eq!(out.frames[0].resource, "pos.v1/stream/fix");
        // Half its horizon of 120 s. The body: 42 bits of time, a map of 1,
        // a section of 33; 10 bytes after the envelope's 8.
        assert_eq!(out.heartbeats.len(), 1);
        assert_eq!(out.heartbeats[0].load, load(1440, 18 + 7));
        // The owner's own: 46 bits, a group's 14, its size's 8, then 34.
        assert_eq!(out.owner_heartbeats[0].load, load(1440, 21 + 7));
        // The heartbeat's 60 s is the keep-alive's own interval, so one may
        // go ahead of each.
        assert_eq!(out.keep_alives, load(1440, 1));
        assert_eq!(
            out.total,
            Load {
                messages: 864 + 1440 + 1440,
                bytes: Some(864 * 107 + 1440 * 25 + 1440),
            },
            "the owner heartbeat, the events and the stream are not in it"
        );
        assert_eq!(out.events[0].load, load(1440, 40 + 7), "one a minute");
        assert_eq!(out.streams[0].load, load(1440, 12 + 7), "the face's 60 s");
        // The far end sends nothing but its keep-alives, four a lease.
        assert_eq!(
            idle.ingress,
            Traffic {
                total: load(1440, 1),
                keep_alives: load(1440, 1),
                ..Traffic::default()
            }
        );
    }

    /// With no heartbeat, `freshness.v1` has the owner put a state again
    /// every half horizon, and a stream with a horizon as often, which the
    /// face slows: both are of an idle day.
    #[test]
    fn a_value_put_again_is_of_the_day() {
        let mut d = deployment(Some(1000));
        d.heartbeats.clear();
        let day = |d: &Deployment| {
            let policy = parse(POLICY).policy.unwrap();
            let faces = plan(&policy, d).unwrap();
            faces.into_iter().next().unwrap().idle.unwrap().egress
        };
        let out = day(&d);
        assert!(out.heartbeats.is_empty() && out.owner_heartbeats.is_empty());
        assert_eq!(out.refreshes.len(), 1);
        assert_eq!(out.refreshes[0].resource, "pos.v1/state/mode");
        assert_eq!(out.refreshes[0].load, load(1440, 9 + 7));
        assert_eq!(out.total.messages, out.keep_alives.messages + 864 + 1440);
        assert_eq!(out.streams.len(), 1);

        let rssi = &mut d.interfaces.get_mut("pos.v1").unwrap()[0][3];
        rssi.annotations
            .insert("freshness.ttl_s".to_owned(), 600.into());
        let out = day(&d);
        assert!(out.streams.is_empty());
        assert_eq!(out.refreshes[1].load, load(1440, 12 + 7), "the face's 60 s");
        assert_eq!(
            out.total.messages,
            out.keep_alives.messages + 864 + 1440 + 1440
        );
    }

    /// Data more often than the keep-alive interval spares it, a streamed
    /// link writes each batch's length, and a period no one states is named
    /// and not guessed.
    #[test]
    fn what_changes_the_count() {
        let often = POLICY
            .replace("every_s = 100", "every_s = 59")
            .replace("\"serial\"", "\"tcp\"");
        let idle = day(&often, Some(1000));
        assert_eq!(idle.egress.keep_alives, load(0, 0));
        assert_eq!(idle.egress.frames[0].load, load(1465, 100 + 9));
        assert_eq!(idle.ingress.keep_alives, load(1440, 3));

        let unlisted: String = POLICY
            .lines()
            .filter(|l| !l.starts_with("frames"))
            .map(|l| format!("{l}\n"))
            .collect();
        let idle = day(&unlisted, None);
        assert_eq!(idle.egress.unstated, ["pos.v1/stream/fix"]);
        assert!(idle.egress.frames.is_empty());
        assert_eq!(
            day(&unlisted, Some(1000)).egress.frames[0].load,
            load(86_400, 107)
        );
    }
}
