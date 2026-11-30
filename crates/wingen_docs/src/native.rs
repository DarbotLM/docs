//! Application policy for declarative native projects. No repository code is evaluated.
use crate::{
    Access, Diagnostic, Result,
    contracts::{self, Docs, Symbol},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(crate) fn metadata(conf: &Docs, path: &str, explicit: Value) -> Value {
    let mut values = serde_json::Map::new();
    for defaults in &conf.templates.defaults {
        if under(path, &defaults.path_prefix) {
            values.extend(defaults.values.clone());
        }
    }
    if let Value::Object(explicit) = explicit {
        values.extend(explicit);
    }
    for collection in &conf.templates.collections {
        if under(path, &collection.path_prefix) {
            values.entry("collection").or_insert(json!(collection.name));
            if let Some(pattern) = &collection.permalink {
                let stem = path.rsplit_once('.').map_or(path, |(p, _)| p);
                let slug = stem.rsplit('/').next().unwrap_or(stem);
                values
                    .entry("permalink")
                    .or_insert(json!(pattern.replace(":collection", &collection.name).replace(":path", stem).replace(":slug", slug)));
            }
        }
    }
    Value::Object(values)
}

pub(crate) fn under(path: &str, prefix: &str) -> bool {
    let prefix = prefix.trim_matches('/');
    prefix.is_empty() || path == prefix || path.strip_prefix(prefix).is_some_and(|s| s.starts_with('/'))
}

pub(crate) fn selection(explicit: &Option<String>, default: &Option<String>, allowed: &[String], kind: &str) -> Result<Option<String>> {
    let selected = explicit.clone().or_else(|| default.clone()).or_else(|| (allowed.len() == 1).then(|| allowed[0].clone()));
    if selected.as_ref().is_some_and(|v| !allowed.contains(v)) {
        return Err(format!("undeclared {kind}"));
    }
    if allowed.len() > 1 && selected.is_none() {
        return Err(format!("select a {kind}; the project declares several"));
    }
    Ok(selected)
}

pub(crate) fn inventories(conf: &mut Docs, root: &Path, repository: &Path, access: &dyn Access) -> Result<()> {
    for file in &conf.wiki.inventories {
        crate::relative(Path::new(file))?;
        let input = crate::text(&root.join(file), repository, access)?;
        let value = contracts::validate("wingen_docfx", serde_json::from_str(&input).map_err(|e| e.to_string())?)?;
        let inventory: contracts::Contract<contracts::Docfx> = serde_json::from_value(value).map_err(|e| e.to_string())?;
        for (domain, roles) in inventory.spec.domains {
            let target = conf.docfx.domains.entry(domain).or_default();
            for role in roles {
                if !target.contains(&role) {
                    target.push(role);
                }
            }
        }
        conf.docfx.symbols.extend(inventory.spec.symbols);
    }
    // Run duplicate UID checks across all merged inventories, not only within each file.
    contracts::validate("wingen_docfx", json!({"schema_version":"1", "spec": conf.docfx}))?;
    Ok(())
}

pub(crate) fn references(conf: &Docs) -> Result<BTreeMap<String, String>> {
    let mut refs = conf.wiki.references.clone();
    for symbol in &conf.docfx.symbols {
        for key in [symbol.uid.clone(), format!("{}:{}:{}", symbol.domain, symbol.role, symbol.uid)] {
            if refs.insert(key.clone(), symbol.target.clone()).is_some_and(|old| old != symbol.target) {
                return Err(format!("conflicting reference: {key}"));
            }
        }
    }
    Ok(refs)
}

pub(crate) fn unsupported(conf: &Docs, diagnostics: &mut Vec<Diagnostic>) {
    if conf.webdocs.base_path != "/" {
        diagnostics.push(Diagnostic::new(
            "native-base-path",
            "wingen.json",
            "The portable site uses local output links; deployment base paths are not yet applied.",
        ));
    }
    if !conf.docswe.source_roots.is_empty() || !conf.docswe.examples.is_empty() {
        diagnostics.push(Diagnostic::new(
            "native-source-extraction",
            "wingen.json",
            "Source extraction and example execution are not implemented; use explicit symbol inventories and Markdown code blocks.",
        ));
    }
    if conf.docswe.agent_actions.iter().any(|a| matches!(a, contracts::AgentAction::ProposeEdit)) {
        diagnostics.push(Diagnostic::new(
            "native-agent-edit",
            "wingen.json",
            "Software-expert edit proposals are declared but no agent execution or editor is implemented.",
        ));
    }
}

pub(crate) struct Expansion<'a> {
    pub config: &'a Docs,
    pub root: &'a Path,
    pub repository: &'a Path,
    pub access: &'a dyn Access,
    pub bytes: usize,
    stack: Vec<PathBuf>,
}
impl<'a> Expansion<'a> {
    pub fn new(config: &'a Docs, root: &'a Path, repository: &'a Path, access: &'a dyn Access) -> Self {
        Self { config, root, repository, access, bytes: 0, stack: vec![] }
    }
    pub fn expand(&mut self, input: &str, source: &Path, metadata: &Value) -> Result<String> {
        let mut expanded = self.includes(input, source)?;
        if let Some(layout) = metadata.get("layout").and_then(Value::as_str) {
            let path = self.config.templates.layouts.get(layout).ok_or_else(|| format!("unknown layout: {layout}"))?;
            crate::relative(Path::new(path))?;
            let template = crate::text(&self.root.join(path), self.repository, self.access)?;
            if template.matches("{{ content }}").count() != 1 {
                return Err("a native layout needs exactly one {{ content }} slot".into());
            }
            self.account(template.len().saturating_add(expanded.len()))?;
            expanded = template.replace("{{ content }}", &expanded);
        }
        // Substitute only declared scalar variables; expressions/filters remain diagnostics.
        let variables = regex::Regex::new(r"\{\{\s*([A-Za-z_][A-Za-z0-9_.]*)\s*\}\}").map_err(|e| e.to_string())?;
        let mut result = String::new();
        let mut end = 0;
        for cap in variables.captures_iter(&expanded) {
            let matched = cap.get(0).ok_or("missing variable match")?;
            let replacement = self.config.templates.variables.get(&cap[1]).map(String::as_str).unwrap_or(matched.as_str());
            self.account(matched.start() - end + replacement.len())?;
            result.push_str(&expanded[end..matched.start()]);
            result.push_str(replacement);
            end = matched.end();
        }
        self.account(expanded.len() - end)?;
        result.push_str(&expanded[end..]);
        Ok(result)
    }
    fn account(&mut self, amount: usize) -> Result<()> {
        self.bytes = self.bytes.saturating_add(amount);
        if self.bytes > crate::MAX_PROJECT_BYTES {
            return Err("expanded content exceeds 64 MiB".into());
        }
        Ok(())
    }
    fn includes(&mut self, input: &str, source: &Path) -> Result<String> {
        self.access.read(source)?;
        let source = source.canonicalize().map_err(|e| e.to_string())?;
        self.access.read(&source)?;
        if self.stack.contains(&source) || self.stack.len() >= 24 {
            return Err("cyclic include or include depth exceeds 24".into());
        }
        self.stack.push(source.clone());
        let mut out = String::new();
        let mut fenced: Option<(char, usize)> = None;
        let mut lines = input.lines().peekable();
        while let Some(line) = lines.next() {
            let trimmed = line.trim();
            let template =
                if fenced.is_none() { trimmed.strip_prefix("{% include ").and_then(|s| s.strip_suffix("%}")).map(str::trim) } else { None };
            let rst = if fenced.is_none() { trimmed.strip_prefix(".. include::").map(str::trim) } else { None };
            let myst = if fenced.is_none() { trimmed.strip_prefix("```{include}").map(str::trim) } else { None };
            if let Some(include) = template.or(rst).or(myst) {
                if myst.is_some() && lines.next().is_none_or(|s| s.trim() != "```") {
                    return Err("native MyST includes require an empty body and a three-backtick closing fence".into());
                }
                if rst.is_some() && lines.peek().is_some_and(|s| s.starts_with("   :")) {
                    return Err("reStructuredText include options are not yet mapped".into());
                }
                let include = include.trim_matches(['\'', '"']);
                if include.is_empty() || Path::new(include).is_absolute() || include.contains(':') {
                    return Err("includes require a local relative path".into());
                }
                let directory = self.config.templates.includes_dir.as_deref().unwrap_or("");
                crate::relative(Path::new(directory))?;
                let path =
                    if template.is_some() { self.root.join(directory).join(include) } else { source.parent().unwrap_or(self.root).join(include) };
                let text = crate::text(&path, self.repository, self.access)?;
                self.account(text.len())?;
                // Included links are required to be content-root absolute until source-span
                // link rebasing is implemented; never silently resolve against the host page.
                if pulldown_cmark::Parser::new(&text).any(|event| match event {
                    pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link { dest_url, .. } | pulldown_cmark::Tag::Image { dest_url, .. }) => {
                        !dest_url.starts_with('/') && !dest_url.contains(':')
                    }
                    _ => false,
                }) {
                    return Err(format!("{}: included links must be content-root absolute or external", path.display()));
                }
                out.push_str(&self.includes(&text, &path)?);
            } else {
                let marker = trimmed.chars().next().unwrap_or(' ');
                let count = trimmed.chars().take_while(|c| *c == marker).count();
                if let Some((open, width)) = fenced {
                    if marker == open && count >= width && trimmed[count..].trim().is_empty() {
                        fenced = None;
                    }
                } else if matches!(marker, '`' | '~') && count >= 3 {
                    fenced = Some((marker, count));
                }
                out.push_str(line);
                out.push('\n');
            }
            if out.len() > crate::MAX_PROJECT_BYTES {
                return Err("expanded content exceeds 64 MiB".into());
            }
        }
        self.stack.pop();
        Ok(out)
    }
}

pub(crate) fn symbols_with_page_uids(pages: &[crate::Page], symbols: &[Symbol]) -> Result<Vec<Symbol>> {
    let mut symbols = symbols.to_vec();
    for page in pages {
        if let Some(uid) = page.metadata.get("uid").and_then(Value::as_str) {
            symbols.push(Symbol {
                uid: uid.into(),
                name: page.title.clone(),
                domain: "std".into(),
                role: "doc".into(),
                target: page.path.clone(),
                language: None,
                signature: None,
                source: None,
            });
        }
    }
    contracts::validate("wingen_docfx", json!({"schema_version":"1", "spec":{"symbols":symbols}}))?;
    Ok(symbols)
}
