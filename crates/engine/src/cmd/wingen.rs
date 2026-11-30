//! Repository publishing commands; every filesystem operation uses the current automation roots.
use crate::{CmdError, CmdResult, CommandSpec, Session, p};
use serde_json::{Value, json};
use std::path::Path;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("wingen.schemas", "Publishing Schemas", "File › Export", schemas).params("{} — list versioned publishing contracts").pure(),
        CommandSpec::new("wingen.schema", "Publishing Schema", "File › Export", schema).params(r#"{"name": string} — return a JSON Schema contract"#).pure(),
        CommandSpec::new("wingen.validate", "Validate Publishing Contract", "File › Export", validate).params(r#"{"name": string, "path": string} — validate a local contract, not framework compatibility"#).pure().when(native),
        CommandSpec::new("wingen.query", "Search Documentation Database", "File › Export", query).params(r#"{"path": string, "text": string} — search a local database snapshot; at most 100 results per kind"#).pure().when(native),
        CommandSpec::new("wingen.capabilities", "Publishing Capabilities", "File › Export", capabilities)
            .params("{} — native coverage and original-toolchain requirements for every known renderer").pure(),
        CommandSpec::new("wingen.discover", "Discover Documentation", "File › Export", discover)
            .params(r#"{"root": string} — discover nested documentation configurations without running them"#).pure().when(native),
        CommandSpec::new("wingen.build", "Build Documentation", "File › Export", build)
            .params(r#"{"root": string, "output": string, "format"?: "wiki"|"site"|"deck"|"docx"|"odt"|"ddb", "options"?: {"docs_root"?: string, "engine"?: string, "title"?: string, "locale"?: string, "version"?: string, "strict"?: bool}} — create new publishing output; partial conversions include diagnostics; strict refuses them"#).pure().when(native),
    ]
}

fn native(_: &Session) -> Option<&'static str> {
    if cfg!(target_arch = "wasm32") { Some("Repository publishing needs native filesystem access") } else { None }
}

struct Policy;
impl wingen_docs::Access for Policy {
    fn read(&self, path: &Path) -> Result<(), String> {
        crate::file_access::check_read(path.to_str().ok_or("repository paths must be UTF-8")?)
    }
    fn write(&self, path: &Path) -> Result<(), String> {
        crate::file_access::check_write(path.to_str().ok_or("output paths must be UTF-8")?)
    }
}

fn capabilities(_: &mut Session, _: &Value) -> CmdResult {
    Ok(json!({"engine": "wingen_docs", "capabilities": wingen_docs::capabilities()}))
}

fn schemas(_: &mut Session, _: &Value) -> CmdResult {
    Ok(json!({"schema_version":"1", "schemas":wingen_docs::contracts::NAMES}))
}
fn schema(_: &mut Session, v: &Value) -> CmdResult {
    wingen_docs::contracts::schema(required(v, "name")?).map_err(CmdError::Failed)
}
fn validate(_: &mut Session, v: &Value) -> CmdResult {
    let value = wingen_docs::contracts::validate_file(required(v, "name")?, Path::new(required(v, "path")?), &Policy).map_err(CmdError::Failed)?;
    Ok(json!({"status":"valid", "scope":"contract", "document":value}))
}
fn query(_: &mut Session, v: &Value) -> CmdResult {
    let needle = required(v, "text")?.to_lowercase();
    if needle.len() > 4096 {
        return Err(CmdError::Params("query exceeds 4096 bytes".into()));
    }
    let value = wingen_docs::contracts::validate_file("wingen_ddb", Path::new(required(v, "path")?), &Policy).map_err(CmdError::Failed)?;
    let db: wingen_docs::contracts::Contract<wingen_docs::contracts::Ddb> =
        serde_json::from_value(value).map_err(|e| CmdError::Failed(e.to_string()))?;
    let documents: Vec<_> =
        db.spec.documents.iter().filter(|d| format!("{} {} {}", d.path, d.title, d.content).to_lowercase().contains(&needle)).collect();
    let symbols: Vec<_> = db
        .spec
        .symbols
        .iter()
        .filter(|s| format!("{} {} {}", s.uid, s.name, s.signature.as_deref().unwrap_or("")).to_lowercase().contains(&needle))
        .collect();
    Ok(json!({"documents":documents.iter().take(100).collect::<Vec<_>>(),"symbols":symbols.iter().take(100).collect::<Vec<_>>(),
        "total_documents":documents.len(),"total_symbols":symbols.len(),"truncated":documents.len()>100 || symbols.len()>100}))
}

fn required<'a>(v: &'a Value, key: &str) -> Result<&'a str, CmdError> {
    p::str(v, key).filter(|s| !s.is_empty()).ok_or_else(|| CmdError::Params(format!("`{key}` is required")))
}

fn discover(_: &mut Session, v: &Value) -> CmdResult {
    let report = wingen_docs::discover(Path::new(required(v, "root")?), &Policy).map_err(CmdError::Failed)?;
    serde_json::to_value(report).map_err(|e| CmdError::Failed(e.to_string()))
}

fn build(_: &mut Session, v: &Value) -> CmdResult {
    let root = Path::new(required(v, "root")?);
    let output = Path::new(required(v, "output")?);
    crate::file_access::check_write(required(v, "output")?).map_err(CmdError::Failed)?;
    let options: wingen_docs::BuildOptions =
        serde_json::from_value(v.get("options").cloned().unwrap_or(json!({}))).map_err(|e| CmdError::Params(e.to_string()))?;
    let format = serde_json::from_value(v.get("format").cloned().unwrap_or(json!("wiki"))).map_err(|e| CmdError::Params(e.to_string()))?;
    let project = wingen_docs::load(root, &options, &Policy).map_err(CmdError::Failed)?;
    let report = wingen_docs::build(&project, format, options.strict, &Policy).map_err(CmdError::Failed)?;
    wingen_docs::write(&report, output, &Policy).map_err(CmdError::Failed)?;
    let files: Vec<_> =
        if format == wingen_docs::Output::Site { report.files.iter().map(|name| output.join(name)).collect() } else { vec![output.to_path_buf()] };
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
        let base = std::env::temp_dir().join(format!("wingen_docs-policy-{}", std::process::id()));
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
        for format in ["docx", "odt"] {
            let destination = output.join(format!("handbook.{format}"));
            let report = crate::file_access::confine(roots.as_ref(), || {
                session.run("wingen.build", &json!({"root": input, "output": destination, "format": format, "options": {"strict": true}}))
            })
            .unwrap();
            assert_eq!(report["files"], json!([destination]));
            assert!(destination.is_file());
            let denied = base.join(format!("outside.{format}"));
            assert!(
                crate::file_access::confine(roots.as_ref(), || {
                    session.run("wingen.build", &json!({"root": input, "output": denied, "format": format}))
                })
                .is_err()
            );
            assert!(!denied.exists());
        }
        for params in [
            json!({"root": input, "output": base.join("outside.html")}),
            json!({"root": output, "output": output.join("other.html")}),
            json!({"root": input, "output": output.join("other.html"), "options": {"docs_root": "../output"}}),
        ] {
            assert!(crate::file_access::confine(roots.as_ref(), || session.run("wingen.build", &params)).is_err());
        }
        assert!(!base.join("outside.html").exists());
        assert!(!output.join("other.html").exists());
        std::fs::write(input.join("contract.json"), r#"{"schema_version":"1","spec":{"title":"Confined"}}"#).unwrap();
        assert!(
            crate::file_access::confine(roots.as_ref(), || session
                .run("wingen.validate", &json!({"name":"wingen_docs","path":input.join("contract.json")})))
            .is_ok()
        );
        for command in ["wingen.validate", "wingen.query"] {
            let (name, content) = if command == "wingen.validate" {
                ("wingen_docs", r#"{"schema_version":"1","spec":{"title":"Outside"}}"#)
            } else {
                ("wingen_ddb", r#"{"schema_version":"1","spec":{}}"#)
            };
            std::fs::write(output.join("outside.json"), content).unwrap();
            assert!(session.run(command, &json!({"name":name,"path":output.join("outside.json"),"text":"handbook"})).is_ok());
            assert!(
                crate::file_access::confine(roots.as_ref(), || session
                    .run(command, &json!({"name":name,"path":output.join("outside.json"),"text":"handbook"})))
                .is_err()
            );
        }
        std::fs::remove_dir_all(base).unwrap();
    }
}
