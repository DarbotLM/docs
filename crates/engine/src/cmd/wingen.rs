//! Repository publishing commands; every filesystem operation uses the current automation roots.
use crate::{CmdError, CmdResult, CommandSpec, Session, p};
use serde_json::{Value, json};
use std::path::Path;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("wingen.capabilities", "Publishing Capabilities", "File › Export", capabilities)
            .params("{} — native coverage and original-toolchain requirements for every known renderer").pure(),
        CommandSpec::new("wingen.discover", "Discover Documentation", "File › Export", discover)
            .params(r#"{"root": string} — discover nested documentation configurations without running them"#).pure().when(native),
        CommandSpec::new("wingen.build", "Build Documentation", "File › Export", build)
            .params(r#"{"root": string, "output": string, "format"?: "wiki"|"site"|"deck", "options"?: {"docs_root"?: string, "engine"?: string, "title"?: string, "strict"?: bool}} — create new portable HTML output; partial conversions include diagnostics; strict refuses them"#).pure().when(native),
        CommandSpec::new("docswe.capabilities", "Documentation Workplace Capabilities", "File › Export", docswe_capabilities)
            .params("{} — local ontology, entropy review and host-assisted doc SWE workflows").pure(),
        CommandSpec::new("docswe.inspect", "Inspect Documentation Workplace", "File › Export", docswe_inspect)
            .params(r#"{"root": string, "workspace_id": string, "project_id": string, "baseline"?: string, "options"?: object} — return a versioned knowledge graph and evidence-grounded review tasks; no files are written"#).pure().when(native),
        CommandSpec::new("docswe.plan", "Plan Documentation Maintenance", "File › Export", docswe_plan)
            .params(r#"{"root": string, "workspace_id": string, "project_id": string, "baseline"?: string, "options"?: object} — propose doc SWE review tasks from the current graph; never execute edits or models"#).pure().when(native),
    ]
}

fn native(_: &Session) -> Option<&'static str> {
    if cfg!(target_arch = "wasm32") { Some("Repository publishing needs native filesystem access") } else { None }
}

struct Policy;
impl docs_wingen::Access for Policy {
    fn read(&self, path: &Path) -> Result<(), String> {
        crate::file_access::check_read(path.to_str().ok_or("repository paths must be UTF-8")?)
    }
    fn write(&self, path: &Path) -> Result<(), String> {
        crate::file_access::check_write(path.to_str().ok_or("output paths must be UTF-8")?)
    }
}

fn capabilities(_: &mut Session, _: &Value) -> CmdResult {
    Ok(json!({
        "engine": "wingen.docs", "application": "wingen_docs", "runtime": "wingen_docswe",
        "capabilities": docs_wingen::capabilities(),
        "workplace_commands": ["docswe.capabilities", "docswe.inspect", "docswe.plan"]
    }))
}

fn docswe_capabilities(_: &mut Session, _: &Value) -> CmdResult {
    Ok(json!({
        "application": "wingen_docs", "runtime": "wingen_docswe", "framework": "docswe", "schema_version": 1,
        "ontology": ["workspace", "project", "document", "section", "symbol", "source", "agent", "task", "artifact"],
        "entropy": ["stale-content", "broken-link", "conflicting-claim", "missing-provenance", "compatibility-gap"],
        "agent_execution": "host-assisted", "automatic_writes": false, "network": false, "models": false,
        "compatibility": docs_wingen::capabilities()
    }))
}

fn docswe_snapshot(v: &Value) -> Result<docs_wingen::docswe::Snapshot, CmdError> {
    let identity = docs_wingen::docswe::Identity { workspace_id: required(v, "workspace_id")?.into(), project_id: required(v, "project_id")?.into() };
    let options = serde_json::from_value(v.get("options").cloned().unwrap_or(json!({}))).map_err(|e| CmdError::Params(e.to_string()))?;
    let baseline = match v.get("baseline") {
        None => None,
        Some(Value::String(path)) if !path.is_empty() => {
            Some(docs_wingen::docswe::read_snapshot(Path::new(path), &Policy).map_err(CmdError::Failed)?)
        }
        _ => return Err(CmdError::Params("baseline must be a nonempty snapshot path".into())),
    };
    docs_wingen::docswe::scan(Path::new(required(v, "root")?), &options, identity, baseline.as_ref(), &Policy).map_err(CmdError::Failed)
}

fn docswe_inspect(_: &mut Session, v: &Value) -> CmdResult {
    serde_json::to_value(docswe_snapshot(v)?).map_err(|e| CmdError::Failed(e.to_string()))
}

fn docswe_plan(_: &mut Session, v: &Value) -> CmdResult {
    let snapshot = docswe_snapshot(v)?;
    Ok(json!({
        "schema_version": snapshot.schema_version,
        "application": snapshot.application, "runtime": snapshot.runtime, "identity": snapshot.identity,
        "execution": "proposal-only",
        "status": if snapshot.findings.is_empty() { "no-detected-findings" } else { "needs-review" },
        "findings": snapshot.findings, "tasks": snapshot.tasks,
        "evidence": snapshot.nodes,
        "limitations": "No model execution, semantic truth verification, source edits, toolchain execution or publication. Review evidence before authorizing a patch."
    }))
}

fn required<'a>(v: &'a Value, key: &str) -> Result<&'a str, CmdError> {
    p::str(v, key).filter(|s| !s.is_empty()).ok_or_else(|| CmdError::Params(format!("`{key}` is required")))
}

fn discover(_: &mut Session, v: &Value) -> CmdResult {
    let report = docs_wingen::discover(Path::new(required(v, "root")?), &Policy).map_err(CmdError::Failed)?;
    serde_json::to_value(report).map_err(|e| CmdError::Failed(e.to_string()))
}

fn build(_: &mut Session, v: &Value) -> CmdResult {
    let root = Path::new(required(v, "root")?);
    let output = Path::new(required(v, "output")?);
    crate::file_access::check_write(required(v, "output")?).map_err(CmdError::Failed)?;
    let options: docs_wingen::BuildOptions =
        serde_json::from_value(v.get("options").cloned().unwrap_or(json!({}))).map_err(|e| CmdError::Params(e.to_string()))?;
    let format = serde_json::from_value(v.get("format").cloned().unwrap_or(json!("wiki"))).map_err(|e| CmdError::Params(e.to_string()))?;
    let project = docs_wingen::load(root, &options, &Policy).map_err(CmdError::Failed)?;
    let report = docs_wingen::build(&project, format, options.strict, &Policy).map_err(CmdError::Failed)?;
    docs_wingen::write(&report, output, &Policy).map_err(CmdError::Failed)?;
    let files: Vec<_> =
        if format == docs_wingen::Output::Site { report.files.iter().map(|name| output.join(name)).collect() } else { vec![output.to_path_buf()] };
    let mut value = serde_json::to_value(report).map_err(|e| CmdError::Failed(e.to_string()))?;
    value["destination"] = json!(output);
    value["files"] = json!(files);
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishing_commands_obey_both_automation_roots() {
        let base = std::env::temp_dir().join(format!("docs-wingen-policy-{}", std::process::id()));
        let input = base.join("input");
        let output = base.join("output");
        std::fs::create_dir_all(&input).unwrap();
        std::fs::create_dir_all(&output).unwrap();
        std::fs::write(input.join("index.md"), "# A confined handbook\n").unwrap();
        let roots = crate::file_access::AutomationRoots::new(Some(&input), Some(&output)).unwrap();
        let mut session = Session::new(docs_doc::Document::new());
        let report = crate::file_access::confine(roots.as_ref(), || {
            session.run("wingen.build", &json!({"root": input, "output": output.join("wiki.html"), "options": {"strict": true}}))
        })
        .unwrap();
        assert_eq!(report["status"], "complete");
        assert_eq!(report["files"], json!([output.join("wiki.html")]));
        assert!(output.join("wiki.html").is_file());
        for params in [
            json!({"root": input, "output": base.join("outside.html")}),
            json!({"root": output, "output": output.join("other.html")}),
            json!({"root": input, "output": output.join("other.html"), "options": {"docs_root": "../output"}}),
        ] {
            assert!(crate::file_access::confine(roots.as_ref(), || session.run("wingen.build", &params)).is_err());
        }
        assert!(!base.join("outside.html").exists());
        assert!(!output.join("other.html").exists());
        let inspection = json!({"root": input, "workspace_id": "test", "project_id": "handbook"});
        let graph = crate::file_access::confine(roots.as_ref(), || session.run("docswe.inspect", &inspection)).unwrap();
        assert_eq!(graph["runtime"], "wingen_docswe");
        let plan = crate::file_access::confine(roots.as_ref(), || session.run("docswe.plan", &inspection)).unwrap();
        assert_eq!(plan["execution"], "proposal-only");
        assert!(!plan["tasks"].as_array().unwrap().is_empty());
        std::fs::write(output.join("baseline.json"), serde_json::to_vec(&graph).unwrap()).unwrap();
        let mut denied_baseline = inspection.clone();
        denied_baseline["baseline"] = json!(output.join("baseline.json"));
        assert!(crate::file_access::confine(roots.as_ref(), || session.run("docswe.inspect", &denied_baseline)).is_err());
        let mut denied_project = inspection;
        denied_project["root"] = json!(output);
        assert!(crate::file_access::confine(roots.as_ref(), || session.run("docswe.plan", &denied_project)).is_err());
        std::fs::remove_dir_all(base).unwrap();
    }
}
