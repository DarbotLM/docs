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
fn document_outputs_are_readable_through_the_cli_and_strict_loss_writes_nothing() {
    let scratch = Scratch(std::env::temp_dir().join(format!("wingen_docs-cli-office-{}", std::process::id())));
    let root = scratch.0.join("source");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("index.md"), "# Native handbook\n\nUseful **instructions**.\n").unwrap();
    for format in ["docx", "odt"] {
        let path = scratch.0.join(format!("handbook.{format}"));
        let result = Command::new(env!("CARGO_BIN_EXE_docs-cli"))
            .args(["wingen", "build"])
            .arg(&root)
            .arg(&path)
            .args(["--format", format, "--strict"])
            .output()
            .unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report["files"], serde_json::json!([path]));
        let text = Command::new(env!("CARGO_BIN_EXE_docs-cli")).arg("text").arg(&path).output().unwrap();
        assert!(text.status.success(), "{}", String::from_utf8_lossy(&text.stderr));
        assert!(String::from_utf8_lossy(&text.stdout).contains("Native handbook"));
    }
    std::fs::write(root.join("index.md"), "Reference[^n].\n\n[^n]: A footnote.\n").unwrap();
    for format in ["docx", "odt"] {
        let path = scratch.0.join(format!("refused.{format}"));
        let result = Command::new(env!("CARGO_BIN_EXE_docs-cli"))
            .args(["wingen", "build"])
            .arg(&root)
            .arg(&path)
            .args(["--format", format, "--strict"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(!path.exists());
    }
}
