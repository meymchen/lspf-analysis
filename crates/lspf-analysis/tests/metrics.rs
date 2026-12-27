#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn metrics_scans_deeper_than_the_open_file_limit() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("deep-{}", std::process::id()));
    let leaf = root.join("d/".repeat(80));
    fs::create_dir_all(&leaf).unwrap();
    fs::write(leaf.join("leaf.rs"), "fn at_the_bottom() {}\n").unwrap();

    // Limit only the CLI, leaving the test runner's descriptors alone.
    let output = Command::new("sh")
        .args(["-c", "ulimit -Sn 64 && exec \"$@\"", "sh"])
        .arg(env!("CARGO_BIN_EXE_lspf-analysis"))
        .args(["metrics", "-j", "2", "-p"])
        .arg(&root)
        .output()
        .unwrap();
    fs::remove_dir_all(root).unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("at_the_bottom"));
}
