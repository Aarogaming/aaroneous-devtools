use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Fixture {
    dir: tempfile::TempDir,
    devtools: PathBuf,
    a: PathBuf,
    b: PathBuf,
    pa: PathBuf,
    pb: PathBuf,
}

fn write(root: &Path, path: &str, contents: impl AsRef<[u8]>) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, contents).unwrap();
}

fn registry(claims: Value) -> String {
    json!({"schema_version":1,"kind":"maelstrom-task-claims","executable":false,"claims":claims})
        .to_string()
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let devtools = dir.path().join("companion");
        let a = dir.path().join("alpha");
        let b = dir.path().join("beta");
        write(
            &devtools,
            "governance/COORDINATION_QUEUE.md",
            "| C1 | x | Review | current owner |\n",
        );
        write(
            &devtools,
            "governance/MULTITHREAD_PROGRAM.md",
            "## Capacity model\n## Priority portfolio\n",
        );
        write(&a, "AGENTS.md", "Alpha instructions");
        write(&b, "AGENTS.md", "Beta instructions");
        write(
            &a,
            "queue.md",
            "- [ ] `X1`: Inspect the registration point\n",
        );
        write(&b, "claims.json", registry(json!([])));
        write(&b, "board.json", json!({"schema_version":1,"kind":"maelstrom-project-workstreams","executable":false,
            "coordination":{"manual_only":true,"automatic_dispatch":false,"claim_registry":"claims.json"},
            "workstreams":[{"id":"X1","status":"backlog","owner":"unassigned","next_task":"Inspect saved evidence",
            "acceptance_criteria":["Cite the input revision"],"depends_on":[]}]}).to_string());
        let profile = |name: &str, source: Value| {
            json!({"version":1,"workspace":name,"instructions":["AGENTS.md"],"evidence":[],"source":source}).to_string()
        };
        write(
            dir.path(),
            "a.json",
            profile(
                "alpha",
                json!({"kind":"markdown_checkbox","key":"X1","path":"queue.md","acceptance":"Cite the source."}),
            ),
        );
        write(
            dir.path(),
            "b.json",
            profile(
                "beta",
                json!({"kind":"workstream_board","key":"X1","path":"board.json"}),
            ),
        );
        let pa = dir.path().join("a.json");
        let pb = dir.path().join("b.json");
        Self {
            dir,
            devtools,
            a,
            b,
            pa,
            pb,
        }
    }

    fn command(&self) -> Command {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_foundation"));
        cli.arg("workspace-cards")
            .arg("--as-of")
            .arg("2026-12-03T00:00:00Z")
            .arg("--devtools-root")
            .arg(&self.devtools)
            .arg("--project")
            .arg(&self.pa)
            .arg(&self.a)
            .arg("--project")
            .arg(&self.pb)
            .arg(&self.b);
        cli
    }

    fn preview(&self) -> (Output, Value) {
        let out = self.command().output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let parsed = serde_json::from_slice(&out.stdout).unwrap();
        (out, parsed)
    }
}

#[test]
fn two_repos_share_one_tick_without_colliding_on_local_ids() {
    let f = Fixture::new();
    let (out, doc) = f.preview();
    assert_eq!(doc["cards"][0]["id"], "alpha/X1");
    assert_eq!(doc["cards"][0]["card"]["agent"], "claude");
    assert_eq!(doc["cards"][1]["id"], "beta/X1");
    assert_eq!(doc["cards"][1]["card"]["agent"], "codex");
    assert_eq!(doc["standby"], json!(["opencode", "gemini"]));
    assert_eq!(doc["schedule_review"]["claimed_or_review_lanes"], 1);
    assert_eq!(doc["dispatch"], false);
    assert_eq!(doc["writes_allowed"], false);
    let report = f.dir.path().join("report.json");
    fs::write(&report, &out.stdout).unwrap();
    assert!(
        f.command()
            .arg("--verify")
            .arg(&report)
            .output()
            .unwrap()
            .status
            .success()
    );
    let mut tampered = doc;
    tampered["cards"][0]["workspace"] = json!("beta");
    fs::write(&report, tampered.to_string()).unwrap();
    assert!(
        !f.command()
            .arg("--verify")
            .arg(&report)
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(&report, out.stdout).unwrap();
    write(&f.b, "AGENTS.md", "Changed ownership instructions");
    assert!(
        !f.command()
            .arg("--verify")
            .arg(&report)
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn conflicting_claim_holds_only_its_workspace() {
    let f = Fixture::new();
    let claim = json!([{"task_id":"T9","workstream_id":"X1","owner":"opencode","state":"active"}]);
    write(&f.b, "claims.json", registry(claim));
    let (_, doc) = f.preview();
    assert_eq!(doc["cards"].as_array().unwrap().len(), 1);
    assert_eq!(doc["cards"][0]["id"], "alpha/X1");
    assert!(
        doc["held"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("owned by opencode")
    );
    write(&f.a, "queue.md", "- [x] `X1`: completed\n");
    let (_, doc) = f.preview();
    assert_eq!(doc["cards"], json!([]));
    assert_eq!(doc["held"].as_array().unwrap().len(), 2);
}

#[test]
fn wrong_root_duplicate_record_and_escaping_registry_never_produce_a_card() {
    let f = Fixture::new();
    let mut changed: Value =
        serde_json::from_slice(&fs::read(f.b.join("board.json")).unwrap()).unwrap();
    changed["coordination"]["claim_registry"] = json!("../claims.json");
    write(&f.b, "board.json", changed.to_string());
    write(&f.a, "queue.md", "- [ ] `X1`: first\n- [ ] `X1`: second\n");
    let (_, doc) = f.preview();
    assert_eq!(doc["cards"], json!([]));
    let errors = doc["held"].to_string();
    assert!(errors.contains("ambiguous checkbox") && errors.contains("workspace-relative"));
    assert!(
        !f.command()
            .arg("--project")
            .arg(&f.pa)
            .arg(&f.a)
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::copy(&f.pb, &f.pa).unwrap();
    let out = f.command().output().unwrap();
    assert!(!out.status.success());
}

#[test]
fn replay_detects_an_intervening_claim_even_if_the_task_text_is_unchanged() {
    let f = Fixture::new();
    let (out, _) = f.preview();
    let report = f.dir.path().join("report.json");
    fs::write(&report, out.stdout).unwrap();
    write(
        &f.b,
        "claims.json",
        registry(
            json!([{"task_id":"X1","workstream_id":"other","owner":"gemini","state":"active"}]),
        ),
    );
    let out = f.command().arg("--verify").arg(report).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("held"));
}

#[test]
fn product_claims_completed_duplicates_and_fenced_examples_do_not_route() {
    let f = Fixture::new();
    for queue in [
        "- [ ] `X1`: inspect (claiming: Alex, today)",
        "- [ ] (claiming: Alex, today) `X1`: inspect",
        "- [ ] `X1`: inspect\n- [x] (completed: Alex, today) `X1`: shipped",
        "  ~~~~text\n~~~\n- [ ] `X1`: example\n  ~~~~",
        "```md\n- [ ] `X1`: example\n```",
    ] {
        write(&f.a, "queue.md", queue);
        let (_, doc) = f.preview();
        assert_eq!(doc["cards"].as_array().unwrap().len(), 1, "{queue}");
        assert_eq!(doc["cards"][0]["workspace"], "beta");
        assert_eq!(doc["held"][0]["workspace"], "alpha");
    }
    write(
        &f.a,
        "queue.md",
        "```\n- [ ] `X1`: example\n```\n- [ ] `X1`: real",
    );
    assert_eq!(f.preview().1["cards"][0]["source_record"]["line"], 4);
}

#[test]
fn unavailable_project_preserves_healthy_cards_and_blocks_verification() {
    let f = Fixture::new();
    fs::rename(&f.a, f.dir.path().join("disconnected")).unwrap();
    for missing_profile in [false, true] {
        if missing_profile {
            fs::remove_file(&f.pa).unwrap();
        }
        let (out, doc) = f.preview();
        assert_eq!(doc["cards"].as_array().unwrap().len(), 1);
        assert_eq!(doc["cards"][0]["workspace"], "beta");
        assert_eq!(doc["held"].as_array().unwrap().len(), 1);
        let report = f.dir.path().join("held.json");
        fs::write(&report, out.stdout).unwrap();
        assert!(
            !f.command()
                .arg("--verify")
                .arg(report)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
}

#[test]
fn overlapping_projects_hold_both_copies_of_the_same_record() {
    let f = Fixture::new();
    let mut profile: Value = serde_json::from_slice(&fs::read(&f.pa).unwrap()).unwrap();
    profile["workspace"] = json!("outer");
    profile["instructions"] = json!(["alpha/AGENTS.md"]);
    profile["source"]["path"] = json!("alpha/queue.md");
    write(f.dir.path(), "outer.json", profile.to_string());
    let out = f
        .command()
        .arg("--project")
        .arg(f.dir.path().join("outer.json"))
        .arg(f.dir.path())
        .output()
        .unwrap();
    assert!(out.status.success());
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["cards"].as_array().unwrap().len(), 1);
    assert_eq!(doc["cards"][0]["workspace"], "beta");
    assert_eq!(doc["held"].as_array().unwrap().len(), 2);
}

#[test]
fn reports_larger_than_one_input_still_verify() {
    let f = Fixture::new();
    write(
        &f.a,
        "queue.md",
        format!("- [ ] `X1`: {}", "a".repeat(8 * 1024 * 1024 - 32)),
    );
    let out = f.command().output().unwrap();
    assert!(out.status.success());
    assert!(out.stdout.len() > 8 * 1024 * 1024);
    let report = f.dir.path().join("large.json");
    fs::write(&report, out.stdout).unwrap();
    assert!(
        f.command()
            .arg("--verify")
            .arg(report)
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn alias_cannot_route_work_with_a_different_claim_registry() {
    let f = Fixture::new();
    write(
        &f.b,
        "claims.json",
        registry(json!([{"task_id":"T9","workstream_id":"X1","owner":"seat","state":"active"}])),
    );
    write(f.dir.path(), "claims.json", registry(json!([])));
    let mut outer: Value = serde_json::from_slice(&fs::read(&f.pb).unwrap()).unwrap();
    outer["workspace"] = json!("outer");
    outer["instructions"] = json!(["beta/AGENTS.md"]);
    outer["source"]["path"] = json!("beta/board.json");
    write(f.dir.path(), "outer.json", outer.to_string());
    let out = f
        .command()
        .arg("--project")
        .arg(f.dir.path().join("outer.json"))
        .arg(f.dir.path())
        .output()
        .unwrap();
    assert!(out.status.success());
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["cards"].as_array().unwrap().len(), 1);
    assert_eq!(doc["cards"][0]["workspace"], "alpha");
    assert!(doc["held"].as_array().unwrap().iter().all(|v| {
        v["reason"]
            .as_str()
            .unwrap()
            .contains("duplicate source record")
    }));
    assert_eq!(doc["held"].as_array().unwrap().len(), 2);
}
