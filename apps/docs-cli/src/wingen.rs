use crate::{Failure, OptionSpec};
use serde_json::json;
use std::io::Write;

const OPTIONS: &[OptionSpec] = &[
    OptionSpec { name: "--docs-root", takes_value: true },
    OptionSpec { name: "--format", takes_value: true },
    OptionSpec { name: "--title", takes_value: true },
    OptionSpec { name: "--engine", takes_value: true },
    OptionSpec { name: "--strict", takes_value: false },
    OptionSpec { name: "--locale", takes_value: true },
    OptionSpec { name: "--version", takes_value: true },
];

pub(super) fn run(args: &[String]) -> Result<(), Failure> {
    let mut session = crate::session(docs_doc::Document::new());
    let subcommand = args.first().map(String::as_str).unwrap_or("");
    let rest = args.get(1..).unwrap_or_default();
    let (id, params) = match subcommand {
        "schemas" if rest.is_empty() => ("wingen.schemas",json!({})),
        "schema" if rest.len()==1 => ("wingen.schema",json!({"name":rest[0]})),
        "validate" if rest.len()==2 => ("wingen.validate",json!({"name":rest[0],"path":rest[1]})),
        "query" if rest.len()==2 => ("wingen.query",json!({"path":rest[0],"text":rest[1]})),
        "capabilities" if rest.is_empty() => ("wingen.capabilities", json!({})),
        "discover" if rest.len() == 1 && !rest[0].starts_with("--") => ("wingen.discover", json!({"root": rest[0]})),
        "build" => {
            crate::validate_options("wingen build", rest, OPTIONS)?;
            let paths = crate::positionals(rest, OPTIONS);
            if paths.len() != 2 {
                return Err("wingen build requires a repository and a new output path".into());
            }
            let mut options = json!({"strict": rest.iter().any(|s| s == "--strict")});
            for (flag, key) in [("--docs-root", "docs_root"), ("--title", "title"), ("--engine", "engine"),("--locale","locale"),("--version","version")] {
                if let Some(value) = crate::arg_value(rest, flag) {
                    options[key] = json!(value);
                }
            }
            (
                "wingen.build",
                json!({"root": paths[0], "output": paths[1], "format": crate::arg_value(rest, "--format").unwrap_or_else(|| "wiki".into()), "options": options}),
            )
        }
        _ => return Err("expected wingen capabilities, schemas, schema <name>, validate <name> <file>, query <database> <text>, discover <repository>, or build <repository> <output>".into()),
    };
    let result = session.run(id, &params).map_err(crate::engine_error)?;
    let partial = result.get("status").and_then(|v| v.as_str()) == Some("partial");
    let json = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
    crate::write_stdout(|out| writeln!(out, "{json}"))?;
    if partial { Err(Failure::Status(2)) } else { Ok(()) }
}
