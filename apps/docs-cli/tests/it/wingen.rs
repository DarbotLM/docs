//! Original synthetic content: exit status and output preservation are part of the CLI contract.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn build(root: &Path, out: &Path, strict: bool) -> Output {
    let mut cli = Command::new(env!("CARGO_BIN_EXE_docs-cli"));
    cli.args(["wingen", "build"]).arg(root).arg(out);
    if strict {
        cli.arg("--strict");
    }
    cli.output().unwrap()
}

#[test]
fn partial_exit_is_distinct_from_success_and_strict_writes_nothing() {
    let scratch = Scratch(std::env::temp_dir().join(format!("docs-cli-wingen-{}", std::process::id())));
    let root = scratch.0.join("source");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("index.mdx"), "# Example\n\n<Card>Component</Card>\n").unwrap();
    let partial = scratch.0.join("partial.html");
    let result = build(&root, &partial, false);
    assert_eq!(result.status.code(), Some(2), "{}", String::from_utf8_lossy(&result.stderr));
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["status"], "partial");
    assert_eq!(report["files"], serde_json::json!([partial]));
    assert!(partial.is_file());

    let refused = scratch.0.join("refused.html");
    let result = build(&root, &refused, true);
    assert_eq!(result.status.code(), Some(1));
    assert!(!refused.exists());
    assert!(result.stdout.is_empty());

    std::fs::remove_file(root.join("index.mdx")).unwrap();
    std::fs::write(root.join("index.md"), "# Published\n").unwrap();
    let complete = scratch.0.join("complete.html");
    assert!(build(&root, &complete, true).status.success());
    let before = std::fs::read(&complete).unwrap();
    assert!(!build(&root, &complete, true).status.success());
    assert_eq!(std::fs::read(&complete).unwrap(), before);
}

#[test]
fn docswe_returns_grounded_graphs_and_plans_without_publishing() {
    let scratch = Scratch(std::env::temp_dir().join(format!("docs-cli-docswe-{}", std::process::id())));
    std::fs::create_dir_all(&scratch.0).unwrap();
    std::fs::write(scratch.0.join("index.md"), "# Handbook\n[Broken](missing.md)\n").unwrap();
    for mode in ["inspect", "plan"] {
        let result = Command::new(env!("CARGO_BIN_EXE_docs-cli"))
            .args(["wingen", "docswe", mode])
            .arg(&scratch.0)
            .args(["--workspace-id", "ac3", "--project-id", "docs"])
            .output()
            .unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report["runtime"], "wingen_docswe");
        assert!(report["findings"].as_array().unwrap().iter().any(|f| f["code"] == "missing-link"));
        assert!(!report["tasks"].as_array().unwrap().is_empty());
    }
    let invalid = Command::new(env!("CARGO_BIN_EXE_docs-cli")).args(["wingen", "docswe", "inspect"]).arg(&scratch.0).output().unwrap();
    assert!(!invalid.status.success(), "stable workspace/project IDs must be explicit");
    assert_eq!(std::fs::read_dir(&scratch.0).unwrap().count(), 1, "inspection/planning never writes");
}
