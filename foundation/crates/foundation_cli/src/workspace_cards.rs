//! Read-only workspace adapters for the existing steward card scheduler.
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

#[derive(clap::Args)]
pub(crate) struct Args {
    /// Repeated pair of absolute paths: workspace profile and project root.
    #[arg(long, num_args = 2, value_names = ["PROFILE", "ROOT"], required = true)]
    project: Vec<PathBuf>,
    /// Devtools checkout containing the canonical queue and multithread program.
    #[arg(long)]
    devtools_root: PathBuf,
    /// UTC snapshot time passed to the steward scheduler.
    #[arg(long)]
    as_of: String,
    #[arg(long, default_value_t = 0)]
    tick: u32,
    /// Rebuild the report from current inputs and require exact content equality.
    #[arg(long)]
    verify: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    version: u32,
    workspace: String,
    instructions: Vec<PathBuf>,
    evidence: Vec<PathBuf>,
    source: Source,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Source {
    MarkdownCheckbox {
        path: PathBuf,
        key: String,
        acceptance: String,
    },
    WorkstreamBoard {
        path: PathBuf,
        key: String,
    },
}

// Hash the exact UTF-8 working files, including any BOM and uncommitted changes.
const INPUT_LIMIT: u64 = 8 * 1024 * 1024;
const REPORT_LIMIT: u64 = 64 * 1024 * 1024;

fn read(path: &Path, limit: u64) -> Result<String> {
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    ensure!(
        file.metadata()?.is_file(),
        "not a regular file: {}",
        path.display()
    );
    let mut text = String::new();
    file.take(limit + 1).read_to_string(&mut text)?;
    ensure!(
        text.len() as u64 <= limit,
        "file exceeds {limit} bytes: {}",
        path.display()
    );
    Ok(text)
}

fn absolute(path: &Path) -> Result<PathBuf> {
    ensure!(
        path.is_absolute(),
        "supply an absolute path: {}",
        path.display()
    );
    path.canonicalize()
        .with_context(|| format!("resolve {}", path.display()))
}

fn within(root: &Path, rel: &Path) -> Result<PathBuf> {
    ensure!(
        !rel.as_os_str().is_empty()
            && rel.components().all(|p| matches!(p, Component::Normal(_)))
            && !rel.to_string_lossy().contains(':'),
        "expected a workspace-relative path: {}",
        rel.display()
    );
    let path = root
        .join(rel)
        .canonicalize()
        .with_context(|| format!("resolve {}", rel.display()))?;
    ensure!(
        path.starts_with(root),
        "path leaves workspace: {}",
        rel.display()
    );
    Ok(path)
}

#[derive(Default)]
struct Inputs {
    hashes: BTreeMap<PathBuf, String>,
    changed: Option<PathBuf>,
}

impl Inputs {
    fn load(&mut self, path: &Path) -> Result<String> {
        let raw = read(path, INPUT_LIMIT)?;
        let digest = steward::chain::digest(&raw);
        match self.hashes.entry(path.to_path_buf()) {
            Entry::Occupied(e) if e.get() != &digest => {
                self.changed = Some(path.to_owned());
                bail!("input changed while routing: {}", path.display());
            }
            Entry::Vacant(e) => {
                e.insert(digest);
            }
            _ => {}
        }
        Ok(raw.trim_start_matches('\u{feff}').to_owned())
    }

    fn project_file(&mut self, root: &Path, rel: &Path) -> Result<String> {
        self.load(&within(root, rel)?)
    }

    fn verify(&self) -> Result<()> {
        if let Some(path) = &self.changed {
            bail!("input changed while routing: {}", path.display());
        }
        for (path, expected) in &self.hashes {
            ensure!(
                &steward::chain::digest(&read(path, INPUT_LIMIT)?) == expected,
                "input changed while routing: {}",
                path.display()
            );
        }
        Ok(())
    }
}

fn id_valid(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

struct Job {
    key: String,
    question: String,
    acceptance: String,
    context: Value,
}

impl Source {
    fn record(&self) -> (&Path, &str) {
        match self {
            Self::MarkdownCheckbox { path, key, .. } | Self::WorkstreamBoard { path, key } => {
                (path, key)
            }
        }
    }
}

// Queue records are top-level list items. Fenced examples can contain literal records.
fn fence_line(row: &str, fence: &mut Option<(u8, usize)>) -> bool {
    let trimmed = row.trim_start_matches(' ');
    if let Some(&ch @ (b'`' | b'~')) = trimmed
        .as_bytes()
        .first()
        .filter(|_| row.len() - trimmed.len() <= 3)
    {
        let n = trimmed.bytes().take_while(|c| *c == ch).count();
        match *fence {
            Some((delimiter, len))
                if delimiter == ch && n >= len && trimmed[n..].trim().is_empty() =>
            {
                *fence = None;
                return true;
            }
            None if n >= 3 && (ch != b'`' || !trimmed[n..].contains('`')) => {
                *fence = Some((ch, n));
                return true;
            }
            _ => {}
        }
    }
    fence.is_some()
}

fn checkbox(
    root: &Path,
    inputs: &mut Inputs,
    path: &Path,
    key: &str,
    acceptance: &str,
) -> Result<Job> {
    let text = inputs.project_file(root, path)?;
    let marker = format!("`{key}`:");
    let mut fence = None;
    let matches: Vec<_> = text
        .lines()
        .enumerate()
        .filter_map(|(line, row)| {
            if fence_line(row, &mut fence) {
                return None;
            }
            let (state, task) = row.strip_prefix("- [")?.split_once("] ")?;
            let lower = task.to_ascii_lowercase();
            let annotations = ["(claiming:", "(claimed:", "(completed:"];
            let annotated = annotations.iter().any(|a| lower.contains(a));
            let item = if annotations.iter().any(|a| lower.starts_with(a)) {
                task.split_once(')')?.1.trim_start()
            } else {
                task
            };
            Some((
                line + 1,
                state,
                annotated,
                item.strip_prefix(&marker)?.trim(),
            ))
        })
        .collect();
    let [(line, state, annotated, task)] = matches.as_slice() else {
        bail!("missing or ambiguous checkbox {key}")
    };
    ensure!(
        *state == " " && !*annotated && !task.is_empty() && !acceptance.trim().is_empty(),
        "checkbox {key} is claimed, closed or incomplete"
    );
    Ok(Job {
        key: key.into(),
        question: format!(
            "Inspect the existing implementation and document the gap for {key}. Queue description: {task}"
        ),
        acceptance: acceptance.into(),
        context: json!({"source":path,"line":line,"status":"unchecked","claim":"requires an exact Devtools lane before implementation"}),
    })
}

#[derive(Deserialize)]
struct Workstream {
    id: String,
    status: String,
    owner: String,
    next_task: String,
    acceptance_criteria: Vec<String>,
    depends_on: Vec<String>,
}

#[derive(Deserialize)]
struct Board {
    schema_version: u32,
    kind: String,
    executable: bool,
    coordination: Coordination,
    workstreams: Vec<Workstream>,
}
#[derive(Deserialize)]
struct Coordination {
    manual_only: bool,
    automatic_dispatch: bool,
    claim_registry: PathBuf,
}
#[derive(Deserialize)]
struct Registry {
    schema_version: u32,
    kind: String,
    executable: bool,
    claims: Vec<Claim>,
}
#[derive(Deserialize)]
struct Claim {
    task_id: String,
    workstream_id: String,
    state: String,
    owner: String,
}

fn workstream(root: &Path, inputs: &mut Inputs, path: &Path, key: &str) -> Result<Job> {
    let board: Board = serde_json::from_str(&inputs.project_file(root, path)?)?;
    ensure!(
        board.schema_version == 1
            && board.kind == "maelstrom-project-workstreams"
            && !board.executable
            && board.coordination.manual_only
            && !board.coordination.automatic_dispatch,
        "unsupported board coordination policy"
    );
    let found: Vec<_> = board.workstreams.iter().filter(|w| w.id == key).collect();
    let [work] = found.as_slice() else {
        bail!("missing or ambiguous workstream {key}")
    };
    ensure!(
        work.status == "backlog" && work.owner == "unassigned" && work.depends_on.is_empty(),
        "{key} is assigned, has prerequisites, or is outside the backlog"
    );
    ensure!(
        !work.next_task.trim().is_empty()
            && !work.acceptance_criteria.is_empty()
            && work
                .acceptance_criteria
                .iter()
                .all(|v| !v.trim().is_empty()),
        "missing job detail for {key}"
    );
    let claims = &board.coordination.claim_registry;
    let registry: Registry = serde_json::from_str(&inputs.project_file(root, claims)?)?;
    ensure!(
        registry.schema_version == 1
            && registry.kind == "maelstrom-task-claims"
            && !registry.executable,
        "unsupported claim registry"
    );
    for claim in &registry.claims {
        ensure!(
            matches!(claim.state.as_str(), "active" | "released"),
            "unknown claim state for {}",
            claim.task_id
        );
        if claim.state == "active" && (claim.workstream_id == key || claim.task_id == key) {
            bail!(
                "{key} has an active claim {} owned by {}",
                claim.task_id,
                claim.owner
            );
        }
    }
    Ok(Job {
        key: key.into(),
        question: format!(
            "Inspect the evidence and identify the remaining work. Board next task: {}",
            work.next_task
        ),
        acceptance: format!(
            "Report current evidence and gaps against these project criteria: {}",
            work.acceptance_criteria.join(" ")
        ),
        context: json!({"source":path,"status":work.status,"board_owner":work.owner,"registry":claims,
            "claim":"no active claim naming this task or workstream; coordinator retains path assignment"}),
    })
}

fn select(root: &Path, inputs: &mut Inputs, profile: &Profile) -> Result<Job> {
    for rel in profile.instructions.iter().chain(&profile.evidence) {
        inputs.project_file(root, rel)?;
    }
    match &profile.source {
        Source::MarkdownCheckbox {
            path,
            key,
            acceptance,
        } => checkbox(root, inputs, path, key, acceptance),
        Source::WorkstreamBoard { path, key } => workstream(root, inputs, path, key),
    }
}

fn preview(args: &Args) -> Result<Value> {
    ensure!(
        args.project.len() >= 2 && args.project.len() % 2 == 0,
        "expected profile/root pairs"
    );
    let devtools = absolute(&args.devtools_root)?;
    let mut inputs = Inputs::default();
    let queue = within(&devtools, Path::new("governance/COORDINATION_QUEUE.md"))?;
    let program = within(&devtools, Path::new("governance/MULTITHREAD_PROGRAM.md"))?;
    let schedule = crate::scheduler::evaluate(
        &queue,
        &program,
        &inputs.load(&queue)?,
        &inputs.load(&program)?,
        3,
    )?;
    let mut roots = BTreeSet::new();
    let mut workspaces = BTreeSet::new();
    let mut candidates = Vec::new();
    let mut record_counts = BTreeMap::new();
    let mut held = Vec::new();
    let mut jobs = BTreeMap::new();
    for pair in args.project.chunks_exact(2) {
        let binding = (|| -> Result<_> {
            let path = absolute(&pair[0])?;
            let profile: Profile = serde_json::from_str(&inputs.load(&path)?)
                .with_context(|| format!("invalid profile {}", path.display()))?;
            ensure!(
                profile.version == 1
                    && id_valid(&profile.workspace)
                    && !profile.instructions.is_empty()
                    && id_valid(profile.source.record().1),
                "unsupported or incomplete workspace profile"
            );
            Ok((path, profile))
        })();
        let (profile_path, profile) = match binding {
            Ok(binding) => binding,
            Err(reason) => {
                held.push(json!({"profile":pair[0],"root":pair[1],"reason":format!("{reason:#}")}));
                continue;
            }
        };
        ensure!(
            workspaces.insert(profile.workspace.to_ascii_lowercase()),
            "duplicate workspace ID: {}",
            profile.workspace
        );
        let root = match absolute(&pair[1]) {
            Ok(root) if root.is_dir() => root,
            result => {
                let reason = result
                    .err()
                    .map_or_else(|| "not a directory".into(), |e| format!("{e:#}"));
                held.push(json!({"workspace":profile.workspace,"profile":profile_path,"root":pair[1],"reason":reason}));
                continue;
            }
        };
        ensure!(
            roots.insert(root.clone()),
            "duplicate workspace root: {}",
            profile.workspace
        );
        let (source, key) = profile.source.record();
        let record = match within(&root, source) {
            Ok(path) => (path, key.to_owned()),
            Err(reason) => {
                held.push(json!({"workspace":profile.workspace,"root":root,"reason":format!("{reason:#}")}));
                continue;
            }
        };
        *record_counts.entry(record.clone()).or_insert(0usize) += 1;
        candidates.push((record, profile, root, profile_path));
    }
    let mut backlog = Vec::new();
    for (record, profile, root, profile_path) in candidates {
        if record_counts[&record] > 1 {
            held.push(json!({"workspace":profile.workspace,"root":root,"reason":format!("duplicate source record {} in {}", record.1, record.0.display())}));
            continue;
        }
        let job = match select(&root, &mut inputs, &profile) {
            Ok(job) => job,
            Err(reason) => {
                held.push(json!({"workspace":profile.workspace,"root":root,"reason":format!("{reason:#}")}));
                continue;
            }
        };
        let id = format!("{}/{}", profile.workspace, job.key);
        let task = format!("[{id}] Read-only evidence review. {}", job.question);
        backlog.push(json!({"id":id,"task":task,"acceptance":job.acceptance}));
        jobs.insert(task,json!({"id":id,"workspace":profile.workspace,"root":root,"profile":profile_path,
            "source_record":job.context,"read_only_inputs":profile.evidence,"instructions":profile.instructions}));
    }
    let agents: Vec<_> = ["claude", "codex", "opencode", "gemini"]
        .iter()
        .map(|name| json!({"name":name,"roles":["observer"]}))
        .collect();
    let snapshot = json!({"now":args.as_of,"agents":agents,"prs":[],"backlog":backlog});
    let assignments =
        steward::cards::build_cards(&snapshot, i64::from(args.tick)).map_err(anyhow::Error::msg)?;
    let mut cards = Vec::new();
    let mut standby = Vec::new();
    for native in assignments {
        if matches!(
            native["inputs"]["kind"].as_str(),
            Some("standby" | "healthy_idle")
        ) {
            standby.push(native["agent"].clone());
            continue;
        }
        let mut entry = jobs
            .remove(native["task"].as_str().context("missing scheduler task")?)
            .context("unexpected scheduler assignment")?;
        entry["card"] = native;
        cards.push(entry);
    }
    inputs.verify()?;
    Ok(
        json!({"kind":"devtools.workspace-card-preview","version":1,"mode":"read-only",
        "dispatch":false,"writes_allowed":false,"tick":args.tick,"as_of":args.as_of,"scope":"selected local backlog items",
        "schedule_review":schedule,"cards":cards,"standby":standby,"held":held,"unassigned":jobs.into_values().collect::<Vec<_>>(),
        "input_sha256":inputs.hashes}),
    )
}

pub(crate) fn run(args: &Args) -> Result<()> {
    let report = preview(args)?;
    if let Some(path) = &args.verify {
        ensure!(
            report["held"].as_array().is_some_and(Vec::is_empty),
            "one or more workspace inputs are held"
        );
        let supplied: Value = serde_json::from_str(
            read(&absolute(path)?, REPORT_LIMIT)?.trim_start_matches('\u{feff}'),
        )?;
        ensure!(
            supplied == report,
            "card report differs from the current workspace inputs or scheduler result"
        );
        println!(
            "verified {} read-only workspace cards",
            report["cards"].as_array().context("missing cards")?.len()
        );
    } else {
        let encoded = serde_json::to_string_pretty(&report)?;
        ensure!(
            (encoded.len() as u64) < REPORT_LIMIT,
            "report exceeds {REPORT_LIMIT} bytes"
        );
        println!("{encoded}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_shared_input_invalidates_all_cards_even_if_restored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("shared-queue.md");
        let mut inputs = Inputs::default();
        std::fs::write(&path, "open").unwrap();
        inputs.load(&path).unwrap();
        std::fs::write(&path, "closed").unwrap();
        assert!(inputs.load(&path).is_err());
        assert_eq!(inputs.hashes[&path], steward::chain::digest("open"));
        assert!(inputs.verify().is_err());
        std::fs::write(&path, "open").unwrap();
        assert!(inputs.verify().is_err());
    }
}
