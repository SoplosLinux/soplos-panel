// The privileged side. The window sends a list of named operations, and this
// same binary, run by pkexec as `--run-ops <file>`, accepts only that closed
// list. A package is named by its id in the catalog, never by the window.

use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

use super::apps::app;

const MAX_OPS_FILE_BYTES: u64 = 4096;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Op {
    Install { id: String },
    Remove { id: String },
    Refresh,
}

fn validate(op: &Op) -> Result<(), String> {
    match op {
        Op::Install { id } | Op::Remove { id } => app(id).map(|_| ()),
        Op::Refresh => Ok(()),
    }
}

fn apt(args: &[&str]) -> Command {
    let mut command = Command::new("/usr/bin/apt-get");
    command.env_clear().env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin").env("DEBIAN_FRONTEND", "noninteractive").env("LC_ALL", "C").args(args);
    command
}

fn run(args: &[&str]) -> Result<(), String> {
    match apt(args).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(format!("apt-get {} failed", args.join(" "))),
        Err(e) => Err(format!("could not run apt-get: {e}")),
    }
}

/// The packages a simulated removal would take away besides the one asked.
fn also_removed(simulation: &str, package: &str) -> Vec<String> {
    simulation
        .lines()
        .filter_map(|line| line.strip_prefix("Remv ").or_else(|| line.strip_prefix("Purg ")))
        .filter_map(|rest| rest.split_whitespace().next())
        .filter(|name| *name != package)
        .map(str::to_string)
        .collect()
}

/// Removing an application never takes anything else with it: a metapackage of
/// the system could depend on it.
fn remove(package: &str) -> Result<(), String> {
    let output = apt(&["-s", "remove", package]).output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("apt could not work out the removal".to_string());
    }
    let others = also_removed(&String::from_utf8_lossy(&output.stdout), package);
    if !others.is_empty() {
        return Err(format!("Not removed: it would also remove {}", others.join(", ")));
    }
    run(&["remove", "-y", package])
}

fn execute(op: &Op) -> bool {
    let result = match op {
        // Installing must not remove anything either.
        Op::Install { id } => app(id).and_then(|a| run(&["install", "-y", "--no-remove", &a.package])),
        Op::Remove { id } => app(id).and_then(|a| remove(&a.package)),
        Op::Refresh => run(&["update"]),
    };
    result.map_err(|e| eprintln!("soplos-panel: {e}")).is_ok()
}

/// Root side, called from main() before Tauri starts when pkexec re-invokes
/// this binary as `--run-ops <file>`. Returns the process exit code: 0 only
/// when every operation succeeded.
pub fn run_ops_file(path: &str) -> i32 {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) => {
            eprintln!("soplos-panel: cannot read the operations file: {e}");
            return 1;
        }
    };
    // Only a regular file written by the user who authenticated is honoured.
    if !meta.file_type().is_file() || meta.len() > MAX_OPS_FILE_BYTES {
        eprintln!("soplos-panel: refusing the operations file");
        return 1;
    }
    if let Ok(uid) = std::env::var("PKEXEC_UID") {
        if meta.uid().to_string() != uid {
            eprintln!("soplos-panel: the operations file does not belong to the requesting user");
            return 1;
        }
    }
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("soplos-panel: cannot read the operations file: {e}");
            return 1;
        }
    };
    let _ = std::fs::remove_file(path);

    let ops: Vec<Op> = match serde_json::from_str(&text) {
        Ok(ops) => ops,
        Err(e) => {
            eprintln!("soplos-panel: invalid operations: {e}");
            return 1;
        }
    };

    let mut results: Vec<bool> = Vec::with_capacity(ops.len());
    for (index, op) in ops.iter().enumerate() {
        let ok = match validate(op) {
            Ok(()) => execute(op),
            Err(e) => {
                eprintln!("soplos-panel: refused operation {index}: {e}");
                false
            }
        };
        results.push(ok);
        // A failed step stops the batch: the later ones were meant to follow it.
        if !ok {
            break;
        }
    }
    for (index, ok) in results.iter().enumerate() {
        println!("@@op {index} {}", if *ok { "ok" } else { "fail" });
    }
    let _ = std::io::stdout().flush();
    if results.len() == ops.len() && results.iter().all(|ok| *ok) {
        0
    } else {
        1
    }
}

// ---- Tauri side: the user's window asks for a batch of operations.

use std::sync::atomic::{AtomicU64, Ordering};

use super::jobs::{failed_job, start_job};

static NEXT_FILE_ID: AtomicU64 = AtomicU64::new(1);

// The request file lives in the user's runtime directory when there is one
// (private to the user), and is created with create_new and mode 0600 so
// nobody can pre-create or read it.
fn write_ops_file(json: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let id = NEXT_FILE_ID.fetch_add(1, Ordering::SeqCst);
    let path = dir.join(format!("soplos-panel-ops-{}-{id}-{nanos}.json", std::process::id()));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)?;
    file.write_all(json.as_bytes())?;
    Ok(path)
}

/// Starts one pkexec job that runs every given operation, in order.
#[tauri::command]
pub fn run_privileged_ops(ops: Vec<Op>) -> u64 {
    if ops.is_empty() {
        return failed_job("No operations given".to_string());
    }
    if let Some(error) = ops.iter().find_map(|op| validate(op).err()) {
        return failed_job(error);
    }
    let json = match serde_json::to_string(&ops) {
        Ok(json) => json,
        Err(e) => return failed_job(format!("Could not encode the operations: {e}")),
    };
    let file = match write_ops_file(&json) {
        Ok(file) => file,
        Err(e) => return failed_job(format!("Could not write the request: {e}")),
    };
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| "soplos-panel".to_string());
    start_job("pkexec", vec![exe, "--run-ops".to_string(), file.to_string_lossy().into_owned()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_apps_of_the_catalog_are_installed() {
        assert!(validate(&Op::Install { id: "store".into() }).is_ok());
        assert!(validate(&Op::Install { id: "openssh-server".into() }).is_err());
        assert!(serde_json::from_str::<Vec<Op>>(r#"[{"op":"run","command":"id"}]"#).is_err());
    }

    #[test]
    fn what_else_a_removal_takes_is_seen() {
        let text = "Reading...\nRemv soplos-store [1]\nRemv soplos-desktop [2]\n";
        assert_eq!(also_removed(text, "soplos-store"), ["soplos-desktop"]);
    }
}
