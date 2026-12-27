//! `zenctl acl gen --into` (#1276): the real binary on a router's own
//! config file. What goes where in the text is the engine's
//! (`zenkey_fleet::acl_into_json5`, tested beside it); this is the file: it
//! is written whole or left as it was, and each exit says which.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROUTER: &str = r#"// rf0's router.
{
  mode: "router",
  transport: {
    auth: { usrpwd: { user: "rf0", password: "s3cret" } }, // ops holds it
    link: { tx: { lease: 10000 } },
  },
  access_control: {
    enabled: true, default_permission: "deny",
    rules: [{ id: "cams", permission: "deny", flows: ["egress"], messages: ["put"], key_exprs: ["cam/**"] }],
    subjects: [], policies: [],
  },
}
"#;

struct Router {
    dir: tempfile::TempDir,
    path: PathBuf,
}

impl Router {
    fn new(name: &str, text: &str) -> Router {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        Router { dir, path }
    }

    fn text(&self) -> String {
        std::fs::read_to_string(&self.path).unwrap()
    }

    /// `acl gen` over the radio's enrollment and its RF face.
    fn acl_gen(&self, more: &[&str]) -> Output {
        let link = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2/link");
        self.run(&link.join("radio.enrollment.toml"), &link, more)
    }

    fn run(&self, enrollment: &Path, link: &Path, more: &[&str]) -> Output {
        self.run_policy(enrollment, link, &link.join("media/rf.face.toml"), more)
    }

    fn run_policy(&self, enrollment: &Path, link: &Path, policy: &Path, more: &[&str]) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_zenctl"));
        for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("ZENCTL_")) {
            c.env_remove(k);
        }
        c.env("ZENKEY_EXPLORER_CONFIG_DIR", self.dir.path().join("home"))
            .args(["acl", "gen", "--enrollment"])
            .arg(enrollment)
            .arg("--contracts")
            .arg(link.join("radio.v1.toml"))
            .arg("--face-policy")
            .arg(policy)
            .args(more)
            .output()
            .unwrap()
    }

    fn at(&self) -> &str {
        self.path.to_str().unwrap()
    }
}

fn said(o: &Output) -> (Option<i32>, String, String) {
    let text = |b: &[u8]| String::from_utf8(b.to_vec()).unwrap();
    (o.status.code(), text(&o.stdout), text(&o.stderr))
}

#[test]
fn the_file_carries_the_plan_and_keeps_the_rest() {
    let r = Router::new("rf0.json5", ROUTER);
    let (code, diff, _) = said(&r.acl_gen(&["--check", "--into", r.at()]));
    assert_eq!(code, Some(1), "it would change");
    assert_eq!(r.text(), ROUTER, "--check writes nothing");

    let (code, out, err) = said(&r.acl_gen(&["--into", r.at()]));
    assert_eq!((code, out.as_str()), (Some(0), ""), "{err}");
    assert!(err.contains("written"), "{err}");
    assert!(
        err.contains("rule cams"),
        "what the plan does not hold: {err}"
    );
    let new = r.text();
    assert!(
        new.contains(
            r#"    auth: { usrpwd: { user: "rf0", password: "s3cret" } }, // ops holds it"#
        )
    );
    assert!(new.contains("tx: { lease: 240000"), "{new}");

    // The diff was of this very change.
    let mut patched = String::new();
    let mut old = ROUTER.split_inclusive('\n');
    for l in diff.lines().skip(2) {
        let (mark, l) = l.split_at(1);
        match mark {
            "@" => {
                let from = l.split(['-', ',', ' ']).nth(2).unwrap();
                let at = ROUTER.lines().count() - old.clone().count();
                for _ in at..from.parse::<usize>().unwrap() - 1 {
                    patched.push_str(old.next().unwrap());
                }
            }
            "+" => patched.push_str(&format!("{l}\n")),
            _ => {
                assert_eq!(old.next(), Some(format!("{l}\n").as_str()));
                if mark == " " {
                    patched.push_str(&format!("{l}\n"));
                }
            }
        }
    }
    patched.extend(old);
    assert_eq!(patched, new, "{diff}");

    // The checks agree, and there is nothing left to do.
    let (code, out, _) = said(&r.acl_gen(&["--check", "--against", r.at()]));
    assert_eq!(code, Some(0), "{out}");
    let (code, out, _) = said(&r.acl_gen(&["--check", "--into", r.at()]));
    assert_eq!((code, out.as_str()), (Some(0), ""));
    let (code, _, err) = said(&r.acl_gen(&["--into", r.at()]));
    assert_eq!(code, Some(0));
    assert!(!err.contains("written"), "{err}");
    assert_eq!(r.text(), new);
}

/// A `keep_last` somebody wrote into the router's file by hand is gone with
/// the new block, unless the face policy states it: `--into` says so
/// (link.v2 §2.24, #1332).
#[test]
fn a_keep_last_the_policy_does_not_state_is_named() {
    let link = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/zk2/link");
    let rf = std::fs::read_to_string(link.join("media/rf.face.toml")).unwrap();
    for (option, named) in [("", true), (", keep_last = true", false)] {
        let r = Router::new(
            "rf0.json5",
            "{ downsampling: [{ id: \"radio:local\", link_protocols: [\"unixsock-stream\"], \
             flows: [\"egress\"], messages: [\"put\"], rules: [{ key_expr: \"site/log\", \
             freq: 0.5, keep_last: true }] }] }\n",
        );
        let policy = r.dir.path().join("rf.face.toml");
        let text = rf.replace("zenoh-1.10.1", "zm-1.10.2-r10")
            + &format!(
                "\n[face.radio.local]\nlimit = [{{ key = \"site/log\", interval_s = 2{option} }}]\n"
            );
        std::fs::write(&policy, text).unwrap();
        let enrollment = link.join("radio.enrollment.toml");
        let (code, _, err) = said(&r.run_policy(&enrollment, &link, &policy, &["--into", r.at()]));
        assert_eq!(code, Some(0), "{err}");
        assert_eq!(err.contains("keep_last on site/log"), named, "{err}");
        assert_eq!(r.text().contains("keep_last: true"), !named, "{}", r.text());
    }
}

#[cfg(unix)]
#[test]
fn the_file_keeps_its_mode_and_a_link_stays_a_link() {
    use std::os::unix::fs::PermissionsExt as _;
    let r = Router::new("rf0.json5", ROUTER);
    std::fs::set_permissions(&r.path, std::fs::Permissions::from_mode(0o640)).unwrap();
    let link = r.dir.path().join("current.json5");
    std::os::unix::fs::symlink("rf0.json5", &link).unwrap();
    let (code, _, err) = said(&r.acl_gen(&["--into", link.to_str().unwrap()]));
    assert_eq!(code, Some(0), "{err}");
    assert_ne!(r.text(), ROUTER, "the file the link names");
    assert!(link.symlink_metadata().unwrap().is_symlink());
    let mode = std::fs::metadata(&r.path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
    let mut left: Vec<_> = std::fs::read_dir(r.dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n != "home")
        .collect();
    left.sort();
    assert_eq!(left, ["current.json5", "rf0.json5"], "nothing beside it");
}

/// A new file replaces the router's, so it takes a directory the user may
/// write; the refusal says so, and not the system's word alone.
#[cfg(unix)]
#[test]
fn a_directory_it_may_not_write_is_said() {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    let r = Router::new("rf0.json5", ROUTER);
    if std::fs::metadata(&r.path).unwrap().uid() == 0 {
        return; // root may write it all the same
    }
    std::fs::create_dir(r.dir.path().join("home")).unwrap();
    let mode = |m| std::fs::set_permissions(r.dir.path(), std::fs::Permissions::from_mode(m));
    mode(0o555).unwrap();
    let (code, _, err) = said(&r.acl_gen(&["--into", r.at()]));
    mode(0o755).unwrap();
    assert_eq!(code, Some(2), "{err}");
    assert!(
        err.contains("a new file cannot be made in") && err.contains("left as it was"),
        "{err}"
    );
    assert_eq!(r.text(), ROUTER);
}

#[test]
fn a_file_it_cannot_make_the_plans_is_left_as_it_was() {
    let marks = "  // zenctl acl gen: begin\n  // zenctl acl gen: end\n";
    let second = format!("{{\n{marks}  downsampling: [],\n}}\n");
    let gateway = "{ gateway: { south: [{ filters: [{ region_names: [\"x\"] }] }] } }\n";
    for (name, text, why) in [
        (
            "rf0.yaml",
            "mode: router\n",
            "writes .json5 and .json files",
        ),
        ("rf0.json5", "{ mode: \"router\"\n", "line 2"),
        ("rf0.json5", second.as_str(), "states `downsampling` twice"),
        // A south region no face plans is the deployment's to take out.
        ("rf0.json5", gateway, "still finds gateway_differs"),
        ("rf0.json5", "{ mode: \"rooter\" }\n", "left as it was"),
    ] {
        let r = Router::new(name, text);
        for more in [&["--into", r.at()][..], &["--check", "--into", r.at()]] {
            let (code, out, err) = said(&r.acl_gen(more));
            assert_eq!((code, out.as_str()), (Some(2), ""), "{text}: {err}");
            assert!(err.contains(why), "{text}: {err}");
            assert_eq!(r.text(), text);
        }
    }

    // A refused principal is a finding, and no file is written around it.
    let r = Router::new("rf0.json5", ROUTER);
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let link = here.join("../examples/zk2/link");
    let e = std::fs::read_to_string(link.join("radio.enrollment.toml")).unwrap();
    let enrollment = r.dir.path().join("e.toml");
    std::fs::write(
        &enrollment,
        format!("{e}\n[[principal]]\nuser = \"stray\"\nservices = [\"lab/nobody\"]\n"),
    )
    .unwrap();
    let (code, _, err) = said(&r.run(&enrollment, &link, &["--into", r.at()]));
    assert_eq!(code, Some(1), "{err}");
    assert!(
        err.contains("REFUSED stray") && err.contains("not written"),
        "{err}"
    );
    assert_eq!(r.text(), ROUTER);

    // --check asks something of a file.
    let (code, _, err) = said(&r.acl_gen(&["--check"]));
    assert_eq!(code, Some(2), "{err}");
    let (code, _, err) = said(&r.acl_gen(&["--check", "--into", r.at(), "--against", r.at()]));
    assert_eq!(code, Some(2), "{err}");
}
