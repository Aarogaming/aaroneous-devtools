//! Read-only workspace adapters for the existing steward card scheduler.
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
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
fn read(path: &Path) -> Result<String> {
    const LIMIT: u64 = 8 * 1024 * 1024;
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    ensure!(
        file.metadata()?.is_file(),
        "not a regular file: {}",
        path.display()
    );
    let mut text = String::new();
    file.take(LIMIT + 1).read_to_string(&mut text)?;
    ensure!(
        text.len() as u64 <= LIMIT,
        "file exceeds 8 MiB: {}",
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
struct Inputs(BTreeMap<PathBuf, String>);

impl Inputs {
    fn load(&mut self, path: &Path) -> Result<String> {
        let raw = read(path)?;
        let digest = steward::chain::digest(&raw);
        if let Some(previous) = self.0.insert(path.to_path_buf(), digest.clone()) {
            ensure!(
                previous == digest,
                "input changed while routing: {}",
                path.display()
            );
        }
        Ok(raw.trim_start_matches('\u{feff}').to_owned())
    }

    fn project_file(&mut self, root: &Path, rel: &Path) -> Result<String> {
        self.load(&within(root, rel)?)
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

fn checkbox(
    root: &Path,
    inputs: &mut Inputs,
    path: &Path,
    key: &str,
    acceptance: &str,
) -> Result<Job> {
    let text = inputs.project_file(root, path)?;
    let marker = format!("`{key}`:");
    let matches: Vec<_> = text
        .lines()
        .enumerate()
        .filter_map(|(line, row)| {
            let (state, task) = row.strip_prefix("- [")?.split_once("] ")?;
            Some((line + 1, state, task.strip_prefix(&marker)?.trim()))
        })
        .collect();
    let [(line, state, task)] = matches.as_slice() else {
        bail!("missing or ambiguous checkbox {key}")
    };
    ensure!(
        *state == " " && !task.is_empty() && !acceptance.trim().is_empty(),
        "checkbox {key} is closed or incomplete"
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
    let mut backlog = Vec::new();
    let mut held = Vec::new();
    let mut jobs = BTreeMap::new();
    for pair in args.project.chunks_exact(2) {
        let profile_path = absolute(&pair[0])?;
        let profile: Profile = serde_json::from_str(&inputs.load(&profile_path)?)
            .with_context(|| format!("invalid profile {}", profile_path.display()))?;
        let root = absolute(&pair[1])?;
        ensure!(
            profile.version == 1
                && id_valid(&profile.workspace)
                && !profile.instructions.is_empty(),
            "unsupported or incomplete workspace profile"
        );
        ensure!(
            root.is_dir()
                && roots.insert(root.clone())
                && workspaces.insert(profile.workspace.to_ascii_lowercase()),
            "duplicate workspace or invalid root: {}",
            profile.workspace
        );
        let job = match select(&root, &mut inputs, &profile) {
            Ok(job) => job,
            Err(reason) => {
                held.push(json!({"workspace":profile.workspace,"root":root,"reason":format!("{reason:#}")}));
                continue;
            }
        };
        ensure!(id_valid(&job.key), "invalid source ID");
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
    for (path, expected) in &inputs.0 {
        ensure!(
            &steward::chain::digest(&read(path)?) == expected,
            "input changed while routing: {}",
            path.display()
        );
    }
    Ok(
        json!({"kind":"devtools.workspace-card-preview","version":1,"mode":"read-only",
        "dispatch":false,"writes_allowed":false,"tick":args.tick,"as_of":args.as_of,"scope":"selected local backlog items",
        "schedule_review":schedule,"cards":cards,"standby":standby,"held":held,"unassigned":jobs.into_values().collect::<Vec<_>>(),
        "input_sha256":inputs.0}),
    )
}

pub(crate) fn run(args: &Args) -> Result<()> {
    let report = preview(args)?;
    if let Some(path) = &args.verify {
        ensure!(
            report["held"].as_array().is_some_and(Vec::is_empty),
            "one or more workspace inputs are held"
        );
        let supplied: Value =
            serde_json::from_str(read(&absolute(path)?)?.trim_start_matches('\u{feff}'))?;
        ensure!(
            supplied == report,
            "card report differs from the current workspace inputs or scheduler result"
        );
        println!(
            "verified {} read-only workspace cards",
            report["cards"].as_array().context("missing cards")?.len()
        );
    } else {
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    Ok(())
}
