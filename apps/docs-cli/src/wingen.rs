use crate::{Failure, OptionSpec};
use serde_json::json;
use std::io::Write;

const OPTIONS: &[OptionSpec] = &[
    OptionSpec { name: "--docs-root", takes_value: true },
    OptionSpec { name: "--format", takes_value: true },
    OptionSpec { name: "--title", takes_value: true },
    OptionSpec { name: "--engine", takes_value: true },
    OptionSpec { name: "--strict", takes_value: false },
];

const DOCSWE_OPTIONS: &[OptionSpec] = &[
    OptionSpec { name: "--workspace-id", takes_value: true },
    OptionSpec { name: "--project-id", takes_value: true },
    OptionSpec { name: "--baseline", takes_value: true },
    OptionSpec { name: "--docs-root", takes_value: true },
    OptionSpec { name: "--engine", takes_value: true },
    OptionSpec { name: "--title", takes_value: true },
];

pub(super) fn run(args: &[String]) -> Result<(), Failure> {
    let mut session = crate::session(docs_doc::Document::new());
    let subcommand = args.first().map(String::as_str).unwrap_or("");
    let rest = args.get(1..).unwrap_or_default();
    let (id, params) = match subcommand {
        "capabilities" if rest.is_empty() => ("wingen.capabilities", json!({})),
        "discover" if rest.len() == 1 && !rest[0].starts_with("--") => ("wingen.discover", json!({"root": rest[0]})),
        "docswe" => docswe(rest)?,
        "build" => {
            crate::validate_options("wingen build", rest, OPTIONS)?;
            let paths = crate::positionals(rest, OPTIONS);
            if paths.len() != 2 {
                return Err("wingen build requires a repository and a new output path".into());
            }
            let mut options = json!({"strict": rest.iter().any(|s| s == "--strict")});
            for (flag, key) in [("--docs-root", "docs_root"), ("--title", "title"), ("--engine", "engine")] {
                if let Some(value) = crate::arg_value(rest, flag) {
                    options[key] = json!(value);
                }
            }
            (
                "wingen.build",
                json!({"root": paths[0], "output": paths[1], "format": crate::arg_value(rest, "--format").unwrap_or_else(|| "wiki".into()), "options": options}),
            )
        }
        _ => {
            return Err(
                "expected wingen capabilities, discover <repository>, build <repository> <output>, or docswe <capabilities|inspect|plan>".into()
            );
        }
    };
    let result = session.run(id, &params).map_err(crate::engine_error)?;
    let partial = result.get("status").and_then(|v| v.as_str()) == Some("partial");
    let json = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
    crate::write_stdout(|out| writeln!(out, "{json}"))?;
    if partial { Err(Failure::Status(2)) } else { Ok(()) }
}

fn docswe(args: &[String]) -> Result<(&'static str, serde_json::Value), Failure> {
    let command = args.first().map(String::as_str).unwrap_or("");
    let rest = args.get(1..).unwrap_or_default();
    if command == "capabilities" && rest.is_empty() {
        return Ok(("docswe.capabilities", json!({})));
    }
    let id = match command {
        "inspect" => "docswe.inspect",
        "plan" => "docswe.plan",
        _ => return Err("expected wingen docswe capabilities, inspect <repository>, or plan <repository>".into()),
    };
    crate::validate_options("wingen docswe", rest, DOCSWE_OPTIONS)?;
    let paths = crate::positionals(rest, DOCSWE_OPTIONS);
    if paths.len() != 1 {
        return Err("wingen docswe inspect/plan requires one repository".into());
    }
    let workspace = crate::arg_value(rest, "--workspace-id").ok_or("docswe requires --workspace-id")?;
    let project = crate::arg_value(rest, "--project-id").ok_or("docswe requires --project-id")?;
    let mut options = json!({});
    for (flag, key) in [("--docs-root", "docs_root"), ("--engine", "engine"), ("--title", "title")] {
        if let Some(value) = crate::arg_value(rest, flag) {
            options[key] = json!(value);
        }
    }
    let mut params = json!({"root": paths[0], "workspace_id": workspace, "project_id": project, "options": options});
    if let Some(baseline) = crate::arg_value(rest, "--baseline") {
        params["baseline"] = json!(baseline);
    }
    Ok((id, params))
}
