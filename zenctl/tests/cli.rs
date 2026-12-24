//! The CLI floor: what `zenctl` prints and what it exits with (#201).
//!
//! Deliberately landed **before** the renderer rewrite (#198/#199) rather than
//! after it. A corpus written afterwards can only pin whatever the refactor
//! happened to produce; this one guards the refactor, so a clap tree that
//! loses a flag or a verb during the move fails here rather than in a release.
//!
//! `trycmd` cases are literate: `tests/cmd/*.trycmd` reads as documentation of
//! the offline surface and is checked as a test. Accept new output with
//! `just snapshots` (`TRYCMD=overwrite cargo test -p zenctl`) — and read the
//! diff, because that reading is the point of the corpus rather than its cost.
//!
//! ## What is in here, and what is not
//!
//! Only verbs that answer **without a bus**. That is more than it sounds:
//! `--help` for every leaf verb (which alone would have caught #195's runs of
//! spaces), the key-expression algebra, `compat` and `schema show` over
//! `--contracts` (zk2, FJ4), `check schema --schema-set`, and both halves of
//! #196's open-failure fork. The cases here that open a session point at
//! `fixtures/dead-bus.json5`, so the only bus outcome this corpus can pin is
//! the exit-2 "no verdict".
//!
//! Verbs that must reach a producer to say anything are pinned by
//! **`tests/live.rs`** (#499): the real binary against an in-process producer
//! on an OS-given port — `get`, `echo`, `rate`, `pub`, `retire`, `service
//! call`, every 0 and 1 of `check expect` and `why`, and the `config` write
//! lifecycle against a double of v1's configuration procedures (#500) — and by
//! **`tests/live_zk2.rs`** (FJ4–FJ6): `service`, `iface`, `graph`,
//! `namespace`, `schema`, `compat`, the acts and reads, and every exit of
//! `doctor` against services the zk2 runtime brings up from the tcgui
//! contracts, namespaced and not. This file used to call anything on a
//! bus "a flake wearing a test's name"; that was true of hand-carved fixed
//! ports, and stopped being true when #301 moved every bus suite to ephemeral
//! ports on in-process sessions — the footing the live suites stand on. Their
//! *rendering* is pinned by the render snapshots as well, which exercise the
//! same code with no process and no network.
//!
//! The files are grouped the way the tree is (#307): `help-<noun>` per noun
//! family, `help-wire` for the verbs that hang off the root, `help-check` for
//! the exit-coded assertions, and the behaviour cases beside them.
//!
//! #201 also asks for a *mechanical* floor — every leaf verb named by at least
//! one case, checked rather than remembered. `the_corpus_names_every_leaf_verb`
//! is that check, and being able to write it is the whole reason `zenctl`
//! grew a library target: it walks the real clap tree rather than a list
//! somebody has to remember to update.
//!
//! ## Exit 2 has one meaning, and the corpus is where that was settled
//!
//! `zenctl key includes 'bad[' x` exits 2 because the expression is invalid
//! (`cmd/key.rs`); `zenctl key includes` exits 2 because clap rejected the
//! usage. Those used to be pinned side by side as a *collision*. They are the
//! same claim now — **2 = no verdict, the question could not be asked** — and
//! the corpus is what made the disagreement visible: two files argued opposite
//! doctrines (`key-algebra` for "your input is a 2",
//! `session-config-error` for "your input is a 1") until #307 wrote the
//! contract down once in `zenctl/src/exit.rs` and moved every refusal onto it.
//!
//! ## Hermeticity
//!
//! Four things would otherwise make this corpus a function of the developer's
//! shell rather than of the code:
//!
//! * `ZENKEY_EXPLORER_CONFIG_DIR` overrides both the config file and the slice
//!   cache (`zenkey-explorer-config`). Unset, a developer with an active context
//!   gets different output than CI.
//! * `COLUMNS` is the width `term_width()` (`src/render/mod.rs`) squeezes a
//!   table to, and it is read before the terminal is. The snapshots are of
//!   tables with no budget, so it is pinned empty, which reads as unset
//!   (#1308). CI does not export it, and an interactive bash sets it without
//!   exporting it, so a squeezed table shows only where something else
//!   exports it. `the_corpus_holds_where_columns_is_exported` runs one case
//!   there.
//! * `--format` carries `env = "ZENCTL_FORMAT"`, and a *set* value makes clap
//!   render the flag as **required** in every usage line — `Usage: zenctl key
//!   includes --format <FORMAT> <A> <B>`, which is not what a user sees. So it
//!   is asserted unset, and the cases that want a table pass `--format table`
//!   explicitly, which reads better in a literate file anyway.
//! * `ZENCTL_CONTEXT` and `ZENCTL_ZENOH_CONFIG` would each silently redirect a
//!   run. `TestCases` has `env()` but no `env_remove()`, so they are guarded by
//!   an assertion instead — see `the_corpus_refuses_an_environment_it_does_not_control`.

use std::path::PathBuf;

/// A config/cache root under the target dir: writable, per-run, and nowhere
/// near the developer's own `~/.config/zenctl`.
fn test_home() -> PathBuf {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli-home");
    std::fs::create_dir_all(&home).expect("create the corpus' config root");
    home
}

fn cases() -> trycmd::TestCases {
    cases_in(test_home())
}

fn cases_in(home: PathBuf) -> trycmd::TestCases {
    let t = trycmd::TestCases::new();
    t.env("ZENKEY_EXPLORER_CONFIG_DIR", home.to_str().unwrap())
        // Set *empty* rather than left alone: empty is the documented default
        // (the base-less bus-root deployment, RFC v1.6), clap renders
        // `[env: ZENCTL_BASE=]` for unset and empty alike, and pinning it stops
        // a developer's export from rewriting every case. `ZENCTL_FORMAT` gets
        // the opposite treatment — see the guard test above.
        .env("ZENCTL_BASE", "")
        // Empty, since `TestCases` removes no variable: it does not parse as
        // a width, so `term_width()` goes on to the terminal, and a case's
        // stdout is a pipe. No table has a budget, which is what the
        // snapshots hold. A shell's exported `COLUMNS` would squeeze every
        // table wider than it (#1308).
        .env("COLUMNS", "")
        // Colour is not in the tree yet (#200), but the corpus is what will
        // prove it changes nothing — so it is pinned off from the start.
        .env("NO_COLOR", "1")
        .env("CLICOLOR_FORCE", "0")
        .env("TERM", "dumb")
        // zenoh logs its connect failures at WARN, and the text carries
        // absolute paths into the *build machine's* cargo registry — a string
        // no snapshot can ever be stable against. Silencing the subscriber is
        // the honest trade: this corpus pins what zenctl says, and zenoh's own
        // diagnostics are not that.
        .env("RUST_LOG", "off");
    t
}

/// A corpus is only reproducible in an environment it controls, and two of the
/// variables that would break it cannot be unset through `TestCases`. Say so
/// in one sentence rather than letting a stray export become a mystery.
#[test]
fn the_corpus_refuses_an_environment_it_does_not_control() {
    for var in [
        "ZENCTL_CONTEXT",
        "ZENKEY_EXPLORER_CONTEXT",
        "ZENCTL_ZENOH_CONFIG",
        // Not merely a different default: a set value makes clap print
        // `Usage: zenctl key includes --format <FORMAT> <A> <B>` — the flag
        // rendered as *required* — in every help text.
        "ZENCTL_FORMAT",
    ] {
        assert!(
            std::env::var_os(var).is_none(),
            "{var} is set in this shell and would redirect every case in the \
             corpus; `trycmd::TestCases` can set variables but not clear them, \
             so unset it before running the tests"
        );
    }
}

#[test]
fn the_offline_surface_prints_what_it_has_always_printed() {
    // `.toml` cases are the ones a console block cannot spell: their input
    // rides stdin (`pub --from ndjson`, #612 FJ8a).
    cases().case("tests/cmd/*.trycmd").case("tests/cmd/*.toml");
}

/// The context/cache family (`tests/cmd/contexts/`) runs in a home of its
/// own. Its cases *write* the home they run in — a context they create is
/// every concurrent case's active context, and any case that loads slices
/// (`blob list --registry …`, session-transport-fallback) fills the cache
/// keyed by whatever context is active at that instant — so sharing the
/// glob's home makes `cache clear`'s pinned `existed:false` a race against
/// trycmd's file scheduling. Same `cli-home` root, so one
/// `rm -rf target/tmp/cli-home` still resets the whole corpus.
#[test]
fn the_stateful_context_family_runs_in_a_home_of_its_own() {
    let home = test_home().join("contexts");
    std::fs::create_dir_all(&home).expect("create the context family's config root");
    cases_in(home).case("tests/cmd/contexts/*.trycmd");
}

/// The case [`the_corpus_holds_where_columns_is_exported`] runs. `replay
/// --dry-run` reads a fixture and writes nothing, and each refusal it lists
/// is a row some 300 cells wide, which a budget of 60 squeezes.
const A_WIDE_TABLE: &str = "tests/cmd/replay-namespace.trycmd";

/// The command of [`A_WIDE_TABLE`] that lists those rows, as the case spells
/// it after `$ zenctl`. No argument of it needs quoting.
const ITS_WIDE_COMMAND: &str =
    "replay --dry-run --format table --color never --namespace prod tests/cmd/fixtures/zk2.zrec";

/// Whether trycmd writes in this run. Under `TRYCMD=overwrite` (`just
/// snapshots`) the glob rewrites a case's file, by the line numbers it read
/// at its start, so nothing else may rewrite [`A_WIDE_TABLE`] meanwhile:
/// neither a second process nor another test in this one.
fn trycmd_writes() -> bool {
    std::env::var_os("TRYCMD").is_some()
}

/// [`A_WIDE_TABLE`] alone, for [`the_corpus_holds_where_columns_is_exported`]
/// to run in a process whose environment it chose. Ignored, and no coverage
/// is lost: the glob runs this case in every run of the corpus.
#[test]
#[ignore = "run by the_corpus_holds_where_columns_is_exported, with COLUMNS exported"]
fn a_wide_table_alone() {
    // `--include-ignored` runs this beside the glob.
    if trycmd_writes() {
        eprintln!("not run: TRYCMD is set, and the glob is what rewrites this case");
        return;
    }
    cases().case(A_WIDE_TABLE);
}

/// A shell's exported `COLUMNS` does not reach the corpus (#1308).
///
/// trycmd hands each case the environment of the test process, and a test
/// cannot change its own beside the other tests' threads. So the test binary
/// runs again on one case, with `COLUMNS=60` exported. First it shows that 60
/// cells cut a table of that case, so that the run can fail.
#[test]
fn the_corpus_holds_where_columns_is_exported() {
    if trycmd_writes() {
        eprintln!("not run: TRYCMD is set, and this test never rewrites a snapshot");
        return;
    }

    // The control: the case still holds a table that 60 cells cut. Were its
    // rows narrower, the run below would pass with no pin at all.
    let case = std::fs::read_to_string(A_WIDE_TABLE).expect("the case file");
    assert!(
        case.lines()
            .any(|line| line == format!("$ zenctl {ITS_WIDE_COMMAND}")),
        "{A_WIDE_TABLE} no longer runs `zenctl {ITS_WIDE_COMMAND}`, the command \
         this test knows a width of 60 squeezes"
    );
    // What the command prints, and how it ended. It exits 1 where it lists
    // a refusal, as the case says (`? 1`), so the status alone says little.
    let run_at = |columns: &str| {
        let run = std::process::Command::new(env!("CARGO_BIN_EXE_zenctl"))
            .args(ITS_WIDE_COMMAND.split_whitespace())
            .env("COLUMNS", columns)
            .env("ZENKEY_EXPLORER_CONFIG_DIR", test_home())
            .env("ZENCTL_BASE", "")
            .env("NO_COLOR", "1")
            .env("RUST_LOG", "off")
            .output()
            .expect("zenctl runs");
        (
            String::from_utf8_lossy(&run.stdout).into_owned(),
            format!("{}\n{}", run.status, String::from_utf8_lossy(&run.stderr)),
        )
    };
    let ((squeezed, _), (whole, its_end)) = (run_at("60"), run_at(""));
    // A command that lists no row, a fixture that moved say, would print
    // the same at any width too.
    assert!(
        whole.lines().any(|line| line.chars().count() > 60),
        "`zenctl {ITS_WIDE_COMMAND}` prints no row wider than 60 cells, so \
         it cannot show what a width does to one. It ended: {its_end}\n{whole}"
    );
    assert!(
        squeezed != whole,
        "`zenctl {ITS_WIDE_COMMAND}` prints the same with COLUMNS=60 as with \
         it empty, so {A_WIDE_TABLE} no longer shows whether the corpus pins \
         it: point this test at a case whose table is wider than 60 cells\n\
         {squeezed}"
    );

    let run = std::process::Command::new(std::env::current_exe().expect("the test binary"))
        .args(["a_wide_table_alone", "--exact", "--ignored"])
        .env("COLUMNS", "60")
        .output()
        .expect("the test binary runs again");
    let (out, err) = (
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr),
    );
    // `1 passed`: a name that matches no test would exit 0 too.
    assert!(
        run.status.success() && out.contains("1 passed"),
        "with COLUMNS=60 exported, {A_WIDE_TABLE} does not print its snapshot. \
         Where the_offline_surface_prints_what_it_has_always_printed fails on \
         this case too, the snapshot is stale. Where it passes, `cases_in` no \
         longer keeps the shell's COLUMNS from a case, and its tables are \
         squeezed to it\n{out}\n{err}"
    );
}

/// Walk the tree the binary actually builds, and collect the leaves.
fn leaves(cmd: &clap::Command, path: &mut Vec<String>, out: &mut Vec<String>) {
    let subs: Vec<&clap::Command> = cmd
        .get_subcommands()
        .filter(|c| c.get_name() != "help")
        .collect();
    if subs.is_empty() {
        out.push(path.join(" "));
        return;
    }
    for sub in subs {
        path.push(sub.get_name().to_string());
        leaves(sub, path, out);
        path.pop();
    }
}

/// Every leaf verb is named by at least one case, so the tree cannot grow in
/// silence.
///
/// A list of verbs kept by hand is a list that goes stale the first time
/// somebody is in a hurry. This walks `Cli::command()` — the same tree the
/// binary parses with — which is what the library target bought.
#[test]
fn the_corpus_names_every_leaf_verb() {
    use clap::CommandFactory as _;

    let cmd = zenctl::cli::Cli::command();
    let mut found = Vec::new();
    leaves(&cmd, &mut Vec::new(), &mut found);

    // Both corpora count: the flat glob and the stateful context family in
    // its own subdirectory (one level is all the layout has).
    let corpus: String = std::fs::read_dir("tests/cmd")
        .expect("the corpus directory")
        .chain(std::fs::read_dir("tests/cmd/contexts").expect("the context family"))
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|x| x == "trycmd"))
        .map(|e| std::fs::read_to_string(e.path()).expect("a case file"))
        .collect();

    let missing: Vec<&String> = found
        .iter()
        .filter(|verb| !corpus.contains(&format!("$ zenctl {verb} ")))
        .collect();
    assert!(
        missing.is_empty(),
        "{} leaf verb(s) appear in no case: {missing:?}\n\
         Every verb owes the corpus at least its `--help`; that alone would \
         have caught the runs of spaces in #195.",
        missing.len()
    );
    // 46 since FJ9 (#612) removed what was left of v1 (`config`, `blob`,
    // `export`, `why`, `check cutover|retired|conform`); the floor catches a
    // walk that stopped short, not a tree that shrank on purpose.
    assert!(
        found.len() >= 40,
        "the walk found only {} leaves — it stopped short somewhere",
        found.len()
    );
}

/// Every short `about` — the one-liners `zenctl --help` and each noun's
/// `--help` list — reads in operator language (#515).
///
/// The command list is the first page an operator reads, and it used to be
/// written for the maintainers: issue numbers, observer rule codes (`P7`,
/// `O4`), RFC section marks and capitals for emphasis. Those belong in the
/// long help of the verb, where they help; this walks the real tree and
/// refuses them in the one line a list shows.
#[test]
fn the_command_lists_speak_to_an_operator() {
    use clap::CommandFactory as _;

    /// Words that are capitals because they are names, not because they shout.
    const ACRONYMS: [&str; 3] = ["TOML", "JSON", "HTTP"];

    fn faults(line: &str) -> Vec<&'static str> {
        let mut out = Vec::new();
        let b = line.as_bytes();
        let follows = |c: u8| {
            b.windows(2).enumerate().any(|(i, w)| {
                w[0] == c && w[1].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_alphanumeric())
            })
        };
        if follows(b'#') {
            out.push("an issue number");
        }
        if follows(b'P') || follows(b'O') || follows(b'D') {
            out.push("a rule code");
        }
        if line.contains("RFC") || line.contains('§') {
            out.push("an RFC citation");
        }
        if line
            .split(|c: char| !(c.is_ascii_alphabetic() || c == '$'))
            // `$EDITOR` is a variable's name, not a raised voice.
            .filter(|w| !w.starts_with('$'))
            .any(|w| {
                w.len() >= 4 && w.bytes().all(|c| c.is_ascii_uppercase()) && !ACRONYMS.contains(&w)
            })
        {
            out.push("a shouted word");
        }
        if line.contains('\n') {
            out.push("more than one line");
        }
        if line.chars().count() > 80 {
            out.push("more than 80 columns");
        }
        out
    }

    fn walk(cmd: &clap::Command, path: &str, bad: &mut Vec<String>, seen: &mut usize) {
        for sub in cmd.get_subcommands().filter(|c| c.get_name() != "help") {
            let here = format!("{path} {}", sub.get_name());
            let about = sub.get_about().map(|a| a.to_string()).unwrap_or_default();
            assert!(!about.is_empty(), "`{here}` has no short help at all");
            *seen += 1;
            let f = faults(&about);
            if !f.is_empty() {
                bad.push(format!("{here}: {f:?}\n    {about}"));
            }
            walk(sub, &here, bad, seen);
        }
    }

    let cmd = zenctl::cli::Cli::command();
    let mut bad = Vec::new();
    let root = cmd.get_about().map(|a| a.to_string()).unwrap_or_default();
    let f = faults(&root);
    if !f.is_empty() {
        bad.push(format!("zenctl: {f:?}\n    {root}"));
    }
    let mut seen = 0;
    walk(&cmd, "zenctl", &mut bad, &mut seen);
    assert!(
        bad.is_empty(),
        "{} short help line(s) speak to the maintainers rather than the \
         operator — move the citation into the long help (the doc comment's \
         second paragraph):\n{}",
        bad.len(),
        bad.join("\n")
    );
    // 75 since FJ4 (#612) retired v1's `topic`, `node`, `base`, `interface`
    // and `registry` for zk2's smaller tree, and 60 since FJ9 removed the
    // rest of v1; the floor catches a walk that stopped short, not a tree
    // that shrank on purpose.
    assert!(
        seen >= 55,
        "the walk saw only {seen} commands — it stopped short"
    );
}
