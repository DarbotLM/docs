//! Bounded mappings for declarative documentation syntax. Unsupported constructs retain
//! their source and carry a diagnostic; this is not a replacement runtime for extensions.
use crate::{
    Diagnostic, Result,
    contracts::{ComponentKind, Navigation},
};
use std::collections::BTreeMap;

pub(crate) struct Content {
    pub markdown: String,
    pub labels: BTreeMap<String, String>,
    pub navigation: Vec<Navigation>,
    pub raw_html: bool,
}

fn quote(title: &str, body: &str) -> String {
    format!("> **{}**\n>\n{}\n\n", title, body.lines().map(|s| format!("> {s}\n")).collect::<String>())
}

fn reference(label: &str, target: &str, role: &str) -> String {
    let label = label.replace('\\', "\\\\").replace('[', "\\[").replace(']', "\\]");
    if role == "doc" {
        let (page, fragment) = target.split_once('#').map_or((target, None), |(p, f)| (p, Some(f)));
        let page = percent_encoding::utf8_percent_encode(page, percent_encoding::NON_ALPHANUMERIC);
        let suffix =
            fragment.map(|f| format!("#{}", percent_encoding::utf8_percent_encode(f, percent_encoding::NON_ALPHANUMERIC))).unwrap_or_default();
        format!("[{label}](/{page}{suffix})")
    } else {
        format!("[{label}](xref:{})", percent_encoding::utf8_percent_encode(target, percent_encoding::NON_ALPHANUMERIC))
    }
}

pub(crate) fn normalize(input: &str, path: &str, components: &BTreeMap<String, ComponentKind>, diagnostics: &mut Vec<Diagnostic>) -> Result<Content> {
    let lines: Vec<_> = input.lines().collect();
    let mut out = Content { markdown: String::new(), labels: BTreeMap::new(), navigation: vec![], raw_html: false };
    let mut headings = Vec::new();
    let mut i = 0;
    let role = regex::Regex::new(r"(?:\{([A-Za-z][\w:-]*)\}|:([A-Za-z][\w:-]*):)`([^`\n]+)`").map_err(|e| e.to_string())?;
    let label = regex::Regex::new(r"^(?:\.\. _([A-Za-z0-9_.-]+):|\(([A-Za-z0-9_.-]+)\)=)$").map_err(|e| e.to_string())?;
    let component = regex::Regex::new(r#"^<(/?)([A-Z][A-Za-z0-9]*)([^>]*)>$"#).map_err(|e| e.to_string())?;
    let raw_source =
        input.lines().filter(|line| !component.captures(line.trim()).is_some_and(|c| components.contains_key(&c[2]))).collect::<Vec<_>>().join("\n");
    out.raw_html =
        pulldown_cmark::Parser::new(&raw_source).any(|e| matches!(e, pulldown_cmark::Event::Html(_) | pulldown_cmark::Event::InlineHtml(_)));
    let attrs = regex::Regex::new(r#"\s+(title|label|href)="([^"]*)""#).map_err(|e| e.to_string())?;
    let mut components_open: Vec<(String, ComponentKind)> = vec![];
    while i < lines.len() {
        if diagnostics.len() > 10_000 {
            return Err("syntax diagnostics exceed the project budget".into());
        }
        let line = lines[i];
        let trimmed = line.trim();
        i += 1;
        if let Some(caps) = label.captures(trimmed) {
            let name = caps.get(1).or_else(|| caps.get(2)).map(|s| s.as_str()).unwrap_or("");
            if out.labels.insert(name.into(), format!("{path}#{name}")).is_some() {
                return Err(format!("{path}: duplicate label {name}"));
            }
            out.markdown.push_str(&format!("\n<a id=\"{name}\"></a>\n\n"));
            continue;
        }
        let fence_char = trimmed.chars().next().unwrap_or(' ');
        let count = trimmed.chars().take_while(|c| *c == fence_char).count();
        if matches!(fence_char, '`' | '~' | ':') && count >= 3 {
            let marker = fence_char.to_string().repeat(count);
            let info = trimmed[count..].trim();
            let mut body = String::new();
            let mut closed = false;
            while i < lines.len() {
                let next = lines[i].trim();
                if next.starts_with(&marker) && next.chars().all(|c| c == fence_char) {
                    i += 1;
                    closed = true;
                    break;
                }
                body.push_str(lines[i]);
                body.push('\n');
                i += 1;
            }
            let directive = info
                .strip_prefix('{')
                .and_then(|s| s.split_once('}'))
                .map(|(name, arg)| (name, arg.trim()))
                .or_else(|| (fence_char == ':').then(|| info.split_once(' ').unwrap_or((info, ""))));
            if let Some((name, arg)) = directive {
                if !closed {
                    diagnostics.push(Diagnostic::new("unclosed-directive", path, "Directive has no closing fence."));
                }
                directive_block(name, arg, &body, path, &mut out, diagnostics);
            } else {
                out.markdown.push_str(line);
                out.markdown.push('\n');
                out.markdown.push_str(&body);
                if closed {
                    out.markdown.push_str(&marker);
                    out.markdown.push('\n');
                }
            }
            continue;
        }
        if path.ends_with(".rst") {
            if i < lines.len() && !trimmed.is_empty() {
                let underline = lines[i].trim();
                let c = underline.chars().next().unwrap_or(' ');
                if underline.chars().count() >= trimmed.chars().count() && "=-~^\"+*#".contains(c) && underline.chars().all(|n| n == c) {
                    let level = headings.iter().position(|v| *v == c).unwrap_or_else(|| {
                        headings.push(c);
                        headings.len() - 1
                    });
                    out.markdown.push_str(&format!("{} {trimmed}\n\n", "#".repeat((level + 1).min(6))));
                    i += 1;
                    continue;
                }
            }
            if let Some((name, arg)) = trimmed.strip_prefix(".. ").and_then(|s| s.split_once("::")) {
                let mut body = String::new();
                while i < lines.len() && (lines[i].trim().is_empty() || lines[i].starts_with("   ")) {
                    body.push_str(lines[i].strip_prefix("   ").unwrap_or(lines[i]));
                    body.push('\n');
                    i += 1;
                }
                directive_block(name.trim(), arg.trim(), &body, path, &mut out, diagnostics);
                continue;
            }
            if trimmed.starts_with(".. ") || trimmed.ends_with("::") || trimmed.starts_with('|') {
                diagnostics.push(Diagnostic::new("rst-construct", path, format!("Unmapped reStructuredText at line {i}: {trimmed}")));
            }
        }
        if let Some(caps) = component.captures(trimmed) {
            let name = &caps[2];
            if let Some(kind) = components.get(name) {
                if &caps[1] == "/" {
                    if components_open.pop().is_none_or(|(open, _)| open != name) {
                        return Err(format!("{path}: mismatched component {name}"));
                    }
                    out.markdown.push_str("\n\n");
                    continue;
                }
                let properties: BTreeMap<_, _> = attrs.captures_iter(&caps[3]).map(|c| (c[1].to_string(), c[2].to_string())).collect();
                if !attrs.replace_all(&caps[3], "").trim().is_empty() {
                    diagnostics.push(Diagnostic::new(
                        "component-props",
                        path,
                        format!("{name}: only literal title, label and href properties are mapped."),
                    ));
                }
                if components_open.len() >= 24 {
                    return Err("component nesting exceeds 24".into());
                }
                components_open.push((name.into(), kind.clone()));
                let title = properties.get("title").or_else(|| properties.get("label")).map(String::as_str).unwrap_or(name);
                if matches!(kind, ComponentKind::Tabs | ComponentKind::CodeGroup | ComponentKind::Admonition) {
                    diagnostics.push(Diagnostic::new(
                        "static-component",
                        path,
                        "This component retains its text sections; interactive selection or admonition styling is not implemented.",
                    ));
                }
                let heading = if let Some(href) = properties.get("href") {
                    if href.contains(':')
                        && !href.starts_with("https://")
                        && !href.starts_with("http://")
                        && !href.starts_with("mailto:")
                        && !href.starts_with("xref:")
                    {
                        diagnostics.push(Diagnostic::new(
                            "component-link",
                            path,
                            "Component link scheme is unsupported and may be removed by sanitization.",
                        ));
                    }
                    format!("[{}]({})", title.replace('[', "\\[").replace(']', "\\]"), href.replace(' ', "%20").replace(')', "%29"))
                } else {
                    title.to_string()
                };
                out.markdown.push_str(&format!("\n### {heading}\n\n"));
                continue;
            }
            diagnostics.push(Diagnostic::new("mdx-component", path, format!("No native mapping for {name}.")));
        }
        if path.ends_with(".mdx") && (trimmed.starts_with("import ") || trimmed.starts_with("export ")) {
            diagnostics.push(Diagnostic::new("mdx-module", path, "MDX modules are retained as text; imports and exports are not executed."));
        }
        let converted = role.replace_all(line, |caps: &regex::Captures<'_>| {
            let kind = caps.get(1).or_else(|| caps.get(2)).map(|s| s.as_str()).unwrap_or("");
            let raw = &caps[3];
            let (title, target) = raw.strip_suffix('>').and_then(|s| s.rsplit_once(" <")).unwrap_or((raw, raw));
            let uid = if matches!(kind, "ref" | "doc") { target.to_string() } else { format!("{kind}:{target}") };
            reference(title, &uid, kind)
        });
        if path.ends_with(".mdx") && (converted.contains('{') || converted.contains('}')) {
            diagnostics.push(Diagnostic::new("mdx-expression", path, format!("Unevaluated MDX expression at line {i}.")));
        }
        out.markdown.push_str(&converted);
        out.markdown.push('\n');
    }
    if !components_open.is_empty() {
        return Err(format!("{path}: unclosed component"));
    }
    Ok(out)
}

fn directive_block(name: &str, arg: &str, body: &str, path: &str, out: &mut Content, notes: &mut Vec<Diagnostic>) {
    match name {
        "note" | "tip" | "warning" | "important" | "caution" | "admonition" => {
            if body.lines().any(|l| l.trim().starts_with(':') || l.contains("```{") || l.contains(".. ") || l.contains("}`")) {
                notes.push(Diagnostic::new(
                    "directive-body",
                    path,
                    "Nested directives, roles and options inside admonitions are retained as text; recursive interpretation is not implemented.",
                ));
            }
            out.markdown.push_str(&quote(if arg.is_empty() { name } else { arg }, body));
        }
        "code-block" | "code" => {
            let fence = "`".repeat(body.lines().map(|l| l.chars().take_while(|c| *c == '`').count()).max().unwrap_or(0).max(2) + 1);
            out.markdown.push_str(&format!("{fence}{arg}\n{body}{fence}\n\n"));
        }
        "toctree" => {
            let mut children = vec![];
            let mut caption = if arg.is_empty() { "Contents".into() } else { arg.to_string() };
            let mut hidden = false;
            for line in body.lines().map(str::trim).filter(|s| !s.is_empty()) {
                if let Some(label) = line.strip_prefix(":caption:") {
                    caption = label.trim().into();
                    continue;
                }
                if line == ":hidden:" {
                    hidden = true;
                    continue;
                }
                if line.starts_with(':') || line.contains('*') {
                    notes.push(Diagnostic::new("toctree-option", path, format!("Unmapped toctree option or glob: {line}")));
                    continue;
                }
                let (label, target) = line.strip_suffix('>').and_then(|s| s.rsplit_once(" <")).unwrap_or((line, line));
                let parent = std::path::Path::new(path).parent().unwrap_or(std::path::Path::new(""));
                let target = if target.starts_with('/') {
                    target.trim_start_matches('/').to_string()
                } else {
                    parent.join(target).to_string_lossy().replace('\\', "/")
                };
                if crate::contracts::local_target(&target).is_err() {
                    notes.push(Diagnostic::new("toctree-target", path, "Only local toctree targets are mapped."));
                    continue;
                }
                children.push(Navigation { label: label.into(), page: Some(target), children: vec![] });
            }
            if !hidden {
                for node in &children {
                    out.markdown.push_str(&format!("- {}\n", reference(&node.label, node.page.as_deref().unwrap_or(""), "doc")));
                }
                out.markdown.push('\n');
            }
            out.navigation.push(Navigation { label: caption, page: None, children });
        }
        _ => {
            notes.push(Diagnostic::new(
                "unsupported-directive",
                path,
                format!("Directive {name} is retained as source; no extension code is executed."),
            ));
            out.markdown.push_str(&quote(&format!("{name} {arg}"), body));
        }
    }
}
