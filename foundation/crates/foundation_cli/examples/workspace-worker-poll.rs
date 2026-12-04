//! Poll approved workspace inboxes serially through the native Devtools worker.
use anyhow::{Context, Result, ensure};
use clap::Parser;
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

#[derive(Parser)]
struct Args {
    #[arg(long)]
    foundation: PathBuf,
    /// Ordered by priority. Each file is an existing local-worker config.
    #[arg(long, required = true)]
    config: Vec<PathBuf>,
    #[arg(long)]
    once: bool,
}

#[derive(Deserialize)]
struct Workspace {
    checkout: PathBuf,
    jobs_directory: PathBuf,
    results_directory: PathBuf,
    archive_directory: PathBuf,
    reservation_directory: PathBuf,
    endpoint: String,
}

fn canonical(path: &Path) -> Result<PathBuf> {
    ensure!(
        path.is_absolute(),
        "expected absolute path: {}",
        path.display()
    );
    fs::canonicalize(path).with_context(|| path.display().to_string())
}

fn snapshot(configs: &[PathBuf]) -> Result<Vec<tempfile::NamedTempFile>> {
    use std::io::Write;
    let mut files = Vec::new();
    let mut roots = HashSet::new();
    let mut directories = Vec::new();
    let mut common = None;
    for path in configs {
        let bytes = fs::read(canonical(path)?)?;
        ensure!(bytes.len() <= 16384, "worker config too large");
        let cfg: Workspace = toml::from_str(std::str::from_utf8(&bytes)?)?;
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(&bytes)?;
        file.flush()?;
        files.push(file);
        ensure!(
            roots.insert(canonical(&cfg.checkout)?),
            "duplicate checkout"
        );
        ensure!(
            matches!(
                cfg.endpoint.as_str(),
                "http://localhost:11434" | "http://127.0.0.1:11434"
            ),
            "expected local Ollama"
        );
        let reservation = canonical(&cfg.reservation_directory)?;
        ensure!(
            common.as_ref().is_none_or(|p| p == &reservation),
            "different worker reservations"
        );
        common = Some(reservation);
        for dir in [
            &cfg.jobs_directory,
            &cfg.results_directory,
            &cfg.archive_directory,
        ] {
            directories.push(canonical(dir)?);
        }
    }
    if let Some(dir) = common {
        directories.push(dir);
    }
    for (i, dir) in directories.iter().enumerate() {
        ensure!(
            roots
                .iter()
                .all(|root| !dir.starts_with(root) && !root.starts_with(dir)),
            "product and worker directories overlap"
        );
        ensure!(
            directories[..i]
                .iter()
                .all(|other| !dir.starts_with(other) && !other.starts_with(dir)),
            "worker directories overlap"
        );
    }
    Ok(files)
}

fn cycle(exe: &Path, configs: &[PathBuf]) -> Result<()> {
    let files = snapshot(configs)?;
    let mut passed = true;
    for (original, file) in configs.iter().zip(&files) {
        let status = Command::new(exe)
            .arg("local-worker-tick")
            .arg("--config")
            .arg(file.path())
            .status()?;
        if !status.success() {
            eprintln!("tick failed for {} ({status})", original.display());
            passed = false;
        }
    }
    ensure!(passed, "one or more workspace ticks failed");
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let exe = canonical(&args.foundation)?;
    loop {
        let result = cycle(&exe, &args.config);
        if args.once {
            return result;
        }
        if let Err(error) = result {
            eprintln!("worker cycle: {error:#}");
        }
        thread::sleep(Duration::from_secs(120));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_survives_profile_replacement() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut fields = Vec::new();
        for name in [
            "checkout",
            "jobs_directory",
            "results_directory",
            "archive_directory",
            "reservation_directory",
        ] {
            let path = dir.path().join(name);
            fs::create_dir(&path)?;
            fields.push(format!(
                "{name} = {}",
                toml::Value::String(path.display().to_string())
            ));
        }
        fields.push("endpoint = 'http://localhost:11434'".into());
        let config = dir.path().join("profile.toml");
        let expected = fields.join("\n");
        fs::write(&config, &expected)?;
        let files = snapshot(std::slice::from_ref(&config))?;
        assert!(snapshot(&[config.clone(), config.clone()]).is_err());
        fs::write(&config, "invalid")?;
        assert_eq!(fs::read_to_string(files[0].path())?, expected);
        Ok(())
    }
}
