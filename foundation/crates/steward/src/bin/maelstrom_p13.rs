//! Read-only P-13 evidence adapter. Pass absolute paths to the Maelstrom
//! coordination directory and the private pin-4a74a922 fixture directory.
//! Output is a historical preflight verdict and a separately scoped handoff
//! status. This command never opens the queue, starts a process, or claims work.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::File,
    io::{self, Read},
    path::Path,
};

const REVISION: &str = "4a74a92203835e21fa476c423aaf57c22a062018";
const RECEIPT: &str = "a416b96e7e116113cfcd7b4f2dd5118f5462eee29ca70f8dc4d0ffb476705de3";
const RUNNER: &str = "d508cfa5fd0a362a40074d7f4c16444e4b3430b6b4562bff8b59bf05658e215d";
const HARNESS: &str = "2d54eaffd6dfe4c23792d57cbe7e76504c924f70593c46324e405313efa70fe6";
// These text pins qualify "open" only at the inspected handoff and record.
const HANDOFF: &str = "e993bd0813a8d7ecb423cf7ab444df372aea2585659d91482e71e242bbff49fe";
const LEDGER: &str = "6ef9139cad9724071834f9bf687d0591dc15d660f8778e11208c6c4d0d83d7e5";

const OBSERVE_LEDGER: &str = "792bdf0bcf2ebcf5aad486a26b1d1fa863ab2cf1bfc5e81268916f73415d4815";

fn digest(bytes: &[u8]) -> String {
    steward::job_service::hex(&Sha256::digest(bytes))
}

fn read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    // Opening a FIFO can wait for a writer, before descriptor checks can run.
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("input exceeds size limit"));
    }
    Ok(bytes)
}

fn document(path: &Path) -> io::Result<String> {
    let text = String::from_utf8(read(path, 4 << 20)?).map_err(io::Error::other)?;
    Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}

fn attach(pipeline: &str, ledger: &str, handoff_pin: &str, ledger_pin: &str) -> &'static str {
    let mut sections = pipeline
        .split_inclusive('\n')
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len();
            Some((start, line))
        })
        .filter(|(_, line)| line.starts_with("## "))
        .peekable();
    let mut section = None;
    while let Some((start, heading)) = sections.next() {
        if heading.starts_with("## P-13 — ") {
            if section.is_some() {
                return "requires-reconciliation";
            }
            let end = sections
                .peek()
                .map_or(pipeline.len(), |(offset, _)| *offset);
            section = Some(pipeline[start..end].trim_end());
        }
    }
    if !section.is_some_and(|text| digest(text.as_bytes()) == handoff_pin) {
        return "requires-reconciliation";
    }
    let current = digest(ledger.trim().as_bytes());
    if current == ledger_pin {
        "open"
    } else if current == OBSERVE_LEDGER {
        "observe-pass-recorded; play-without-target-open"
    } else {
        "requires-reconciliation"
    }
}

fn inspect(docs: &Path, fixture: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    if !docs.is_absolute() || !fixture.is_absolute() {
        return Err("both inputs must be absolute paths".into());
    }
    for (name, expected, limit) in [
        ("repaired.exe", RUNNER, 256 << 20),
        ("check.py", HARNESS, 1 << 20),
        ("results.json", RECEIPT, 1 << 20),
    ] {
        if digest(&read(&fixture.join(name), limit)?) != expected {
            return Err(format!("digest mismatch for {name}").into());
        }
    }
    // Pinning the complete receipt binds all four positives and seven negatives.
    let pipeline = document(&docs.join("PIPELINE.md"))?;
    let ledger = document(&docs.join("LIVE_QUALIFICATION_RECORD.md"))?;
    Ok(
        json!({"workspace":"autowizard101","card":"P-13","mode":"read-only","preflight-window":{"status":"verified","scope":"saved private fixture","revision":REVISION,"receipt_sha256":RECEIPT,"executable_sha256":RUNNER,"harness_sha256":HARNESS},"onboard-start":{"status":attach(&pipeline,&ledger,HANDOFF,LEDGER),"evidence_scope":"supplied handoff and qualification record"},"pipeline_sha256":digest(pipeline.as_bytes()),"qualification_record_sha256":digest(ledger.as_bytes())}),
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths: Vec<_> = env::args_os().skip(1).collect();
    let [docs, fixture] = paths.as_slice() else {
        return Err("usage: maelstrom_p13 ABS_COORDINATION_DIR ABS_FIXTURE_DIR".into());
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&inspect(Path::new(docs), Path::new(fixture))?)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_directory_before_open() {
        let directory = std::env::temp_dir();
        assert_eq!(
            read(&directory, 1).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn verifies_only_the_pinned_unique_handoff_and_ledger() {
        let item = "## P-13 — fixture\nCodex result:";
        let hp = digest(item.as_bytes());
        let lp = digest(b"record");
        let check = |p: &str, l: &str| attach(p, l, &hp, &lp);
        assert_eq!(
            check(&format!("## Other\na\n{item}\n## Later\nx"), "record"),
            "open"
        );
        for changed in [
            String::new(),
            format!("## {item}"),
            format!("{item} PASS"),
            format!("{item}\n{item}"),
        ] {
            assert_eq!(check(&changed, "record"), "requires-reconciliation");
        }
        assert_eq!(check(item, "new verdict"), "requires-reconciliation");
    }
    #[test]
    fn rejects_ambient_inputs() {
        assert!(inspect(Path::new("."), Path::new(".")).is_err());
    }
}
