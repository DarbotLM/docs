use crate::{Access, Engine, Result, Site};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BuildOptions {
    /// Relative to the repository, not the process working directory.
    pub docs_root: Option<String>,
    pub engine: Option<Engine>,
    pub title: Option<String>,
    /// Refuse publication when any content cannot be represented faithfully.
    pub strict: bool,
    pub locale: Option<String>,
    pub version: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Diagnostic {
    pub code: String,
    pub source: String,
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(code: &str, source: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), source: source.into(), message: message.into() }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Page {
    /// Relative to the selected content root; used to resolve Markdown links.
    pub path: String,
    pub title: String,
    pub route: String,
    pub metadata: Value,
    pub markdown: String,
    #[serde(skip)]
    pub(crate) source: PathBuf,
}

#[derive(Clone, Debug, Serialize)]
pub struct NavItem {
    pub label: String,
    pub page: String,
}

pub(crate) fn nav_matches(page: &Page, item: &NavItem) -> bool {
    let target = item.page.trim_matches('/');
    target == page.path || target == page.route || page.path.rsplit_once('.').is_some_and(|(stem, _)| stem == target)
}

#[derive(Clone, Debug, Serialize)]
pub struct Project {
    pub title: String,
    pub engine: Engine,
    pub pages: Vec<Page>,
    pub navigation: Vec<NavItem>,
    pub navigation_tree: Vec<crate::contracts::Navigation>,
    pub symbols: Vec<crate::contracts::Symbol>,
    pub references: BTreeMap<String, String>,
    pub locale: Option<String>,
    pub version: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
    pub configuration: Value,
    #[serde(skip)]
    pub(crate) repository: PathBuf,
    #[serde(skip)]
    pub(crate) content_root: PathBuf,
    #[serde(skip)]
    pub(crate) site_root: PathBuf,
}

pub(crate) fn is_markdown(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "md" | "markdown" | "mdx"))
}

fn selected(root: &Path, options: &BuildOptions, access: &dyn Access) -> Result<Site> {
    if options.engine.is_some_and(|e| matches!(e, Engine::Html | Engine::Ooxml | Engine::Opendocument)) {
        return Err("this engine is not a repository Markdown input; inspect wingen.capabilities for supported inputs".into());
    }
    let discovery = crate::discover(root, access)?;
    if options.engine.is_none_or(|e| e == Engine::Wingen)
        && let Some(site) = discovery.sites.iter().find(|s| s.engine == Engine::Wingen && s.root.is_empty())
    {
        return Ok(site.clone());
    }
    let candidates: Vec<_> = discovery.sites.iter().filter(|s| options.engine.is_none_or(|e| e == s.engine)).collect();
    let roots: std::collections::BTreeSet<_> = candidates.iter().map(|s| &s.root).collect();
    if roots.len() > 1 {
        return Err(format!("multiple documentation roots; set docs_root explicitly: {}", roots.into_iter().cloned().collect::<Vec<_>>().join(", ")));
    }
    if candidates.iter().map(|s| s.engine).collect::<std::collections::BTreeSet<_>>().len() > 1 {
        return Err("multiple documentation engines at this root; select an engine explicitly".into());
    }
    if let Some(site) = candidates.iter().find(|s| s.config.ends_with("mkdocs.yml")).or_else(|| candidates.first()) {
        return Ok((*site).clone());
    }
    if options.engine.is_some() && !discovery.sites.is_empty() {
        return Err("the requested engine does not match the selected documentation root".into());
    }
    let docs = root.join("docs");
    access.read(&docs)?;
    let fallback = if docs.is_dir() { "docs" } else { "" };
    Ok(Site { root: fallback.into(), config: String::new(), engine: options.engine.unwrap_or(Engine::Markdown) })
}

fn config(site: &Site, root: &Path, access: &dyn Access, notes: &mut Vec<Diagnostic>) -> Result<Value> {
    if site.config.is_empty() {
        return Ok(Value::Null);
    }
    let path = root.join(&site.config);
    let input = crate::text(&path, root, access)?;
    let parsed = match path.extension().and_then(|s| s.to_str()) {
        Some("json") => serde_json::from_str(&input).map_err(|e| e.to_string()),
        Some("yml" | "yaml") => serde_yaml_ng::from_str::<Value>(&input).map_err(|e| e.to_string()),
        _ => {
            notes.push(Diagnostic::new(
                "unsupported-config",
                &site.config,
                "This configuration format is detected but not interpreted; custom routes, plugins and generated pages need the original toolchain.",
            ));
            return Ok(Value::Null);
        }
    };
    parsed.map_err(|e| format!("{}: invalid configuration: {e}", site.config))
}

fn content_directory(engine: Engine, site: &Path, conf: &Value, access: &dyn Access) -> Result<String> {
    access.read(&site.join("docs"))?;
    Ok(match engine {
        Engine::Wingen => conf.pointer("/spec/content_dir").and_then(Value::as_str).unwrap_or("").into(),
        Engine::Starlight => "src/content/docs".into(),
        Engine::Mkdocs => conf.get("docs_dir").and_then(Value::as_str).unwrap_or("docs").into(),
        Engine::Hexo => conf.get("source_dir").and_then(Value::as_str).unwrap_or("source").into(),
        Engine::Jekyll => conf.get("source").and_then(Value::as_str).unwrap_or("").into(),
        Engine::Docusaurus if site.join("docs").is_dir() => "docs".into(),
        _ => String::new(),
    })
}

fn front_matter(text: &str) -> Result<(Value, &str)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text.strip_prefix("---\n") else {
        return Ok((Value::Null, text));
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if matches!(line.trim_end(), "---" | "...") {
            let value = serde_yaml_ng::from_str::<Value>(&rest[..offset]).map_err(|e| format!("invalid YAML front matter: {e}"))?;
            if !value.is_object() && !value.is_null() {
                return Err("front matter must be a mapping".into());
            }
            return Ok((value, &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err("unterminated YAML front matter".into())
}

fn default_route(path: &str) -> String {
    let without = path.rsplit_once('.').map(|(s, _)| s).unwrap_or(path);
    let parts: Vec<_> = without.split('/').collect();
    if parts.last().is_some_and(|v| v.eq_ignore_ascii_case("index") || v.eq_ignore_ascii_case("readme")) {
        parts[..parts.len() - 1].join("/")
    } else {
        without.into()
    }
}

fn selected_editions(native: Option<&crate::contracts::Docs>, options: &BuildOptions) -> Result<(Option<String>, Option<String>)> {
    if let Some(conf) = native {
        Ok((
            crate::native::selection(&options.locale, &conf.webdocs.default_locale, &conf.webdocs.locales, "locale")?,
            crate::native::selection(&options.version, &conf.webdocs.default_version, &conf.webdocs.versions, "version")?,
        ))
    } else if options.locale.is_some() || options.version.is_some() {
        Err("locale/version selection requires wingen.json".into())
    } else {
        Ok((None, None))
    }
}

pub fn load(path: &Path, options: &BuildOptions, access: &dyn Access) -> Result<Project> {
    let repository = crate::root(path, access)?;
    let start = match &options.docs_root {
        Some(p) => {
            crate::relative(Path::new(p))?;
            crate::root(&repository.join(p), access)?
        }
        None => repository.clone(),
    };
    if !start.starts_with(&repository) {
        return Err("documentation root leaves the repository".into());
    }
    let site = selected(&start, options, access)?;
    let site_root = crate::root(&start.join(&site.root), access)?;
    let mut diagnostics = Vec::new();
    let configuration = config(&site, &start, access, &mut diagnostics)?;
    let mut native = if site.engine == Engine::Wingen { Some(crate::contracts::docs(&configuration)?) } else { None };
    if let Some(conf) = &mut native {
        crate::native::inventories(conf, &site_root, &repository, access)?;
        crate::native::unsupported(conf, &mut diagnostics);
    }
    let (locale, version) = selected_editions(native.as_ref(), options)?;
    let content = content_directory(site.engine, &site_root, &configuration, access)?;
    crate::relative(Path::new(&content))?;
    let content_root = crate::root(&site_root.join(content), access)?;
    if !content_root.starts_with(&repository) {
        return Err("configured content directory leaves the repository".into());
    }
    let title = options
        .title
        .clone()
        .or_else(|| native.as_ref().map(|c| c.title.clone()))
        .or_else(|| ["site_name", "title", "name"].into_iter().find_map(|k| configuration.get(k)?.as_str().map(String::from)))
        .unwrap_or_else(|| repository.file_name().unwrap_or_default().to_string_lossy().to_string());
    let mut pages = Vec::new();
    let mut source_navigation = Vec::new();
    let mut source_references = BTreeMap::new();
    let mut total = 0;
    let mut routes = BTreeMap::new();
    for key in ["plugins", "markdown_extensions", "extensions", "theme", "collections", "defaults", "permalink", "skip_render", "build"] {
        if configuration.get(key).is_some() {
            diagnostics.push(Diagnostic::new(
                "unsupported-setting",
                &site.config,
                format!("The {key} setting is not applied by the portable renderer."),
            ));
        }
    }
    let exclusions: Vec<_> = if let Some(conf) = &native {
        conf.exclude.iter().map(String::as_str).collect()
    } else {
        configuration.get("exclude").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect()
    };
    for pattern in &exclusions {
        if pattern.contains(['*', '?', '[']) {
            return Err(format!("unsupported exclusion pattern {pattern:?}; select a documentation root without glob exclusions"));
        }
    }
    for file in crate::files(&content_root, access)? {
        let rel = crate::relative(file.strip_prefix(&content_root).map_err(|e| e.to_string())?)?;
        if exclusions.iter().any(|p| rel == p.trim_matches('/') || rel.starts_with(&format!("{}/", p.trim_matches('/')))) {
            continue;
        }
        if native.as_ref().is_some_and(|c| {
            c.templates.includes_dir.as_ref().is_some_and(|d| crate::native::under(&rel, d)) || c.templates.layouts.values().any(|p| p == &rel)
        }) {
            continue;
        }
        if !is_markdown(&file) && !file.extension().is_some_and(|e| e == "rst") {
            continue;
        }
        if site.engine == Engine::Jekyll && rel.split('/').any(|c| matches!(c, "_includes" | "_layouts" | "_sass")) {
            continue;
        }
        let source = crate::text(&file, &repository, access)?.replace("\r\n", "\n");
        total += source.len();
        if total > crate::MAX_PROJECT_BYTES || pages.len() >= 2000 {
            return Err("documentation exceeds the native build budget (64 MiB / 2000 pages)".into());
        }
        let (metadata, body) = front_matter(&source).map_err(|e| format!("{rel}: {e}"))?;
        let metadata = if let Some(conf) = &native { crate::native::metadata(conf, &rel, metadata) } else { metadata };
        if [(&locale, "locale"), (&version, "version")].iter().any(|(selected, key)| {
            selected.as_ref().is_some_and(|selected| metadata.get(*key).and_then(Value::as_str).is_some_and(|v| v != selected))
        }) {
            continue;
        }
        if metadata.get("draft").and_then(Value::as_bool) == Some(true) || metadata.get("published").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let body = if let Some(conf) = &native {
            let mut expansion = crate::native::Expansion::new(conf, &content_root, &repository, access);
            let body = expansion.expand(body, &file, &metadata)?;
            total = total.saturating_add(expansion.bytes);
            if total > crate::MAX_PROJECT_BYTES {
                return Err("expanded project exceeds 64 MiB".into());
            }
            body
        } else {
            body.into()
        };
        let mut page_title = metadata
            .get("title")
            .and_then(Value::as_str)
            .map(String::from)
            .or_else(|| body.lines().find_map(|l| l.strip_prefix("# ").map(str::trim).map(String::from)))
            .unwrap_or_else(|| file.file_stem().unwrap_or_default().to_string_lossy().replace(['-', '_'], " "));
        let route = metadata
            .get("slug")
            .or_else(|| metadata.get("permalink"))
            .and_then(Value::as_str)
            .map(|s| s.trim_matches('/').trim_end_matches(".html").to_string())
            .unwrap_or_else(|| default_route(&rel));
        if route.contains([':', '\\', '?', '#']) || crate::relative(Path::new(&route)).is_err() {
            return Err(format!("{rel}: unsupported route {route:?}"));
        }
        if let Some(other) = routes.insert(route.clone(), rel.clone()) {
            return Err(format!("route collision {route:?}: {other} and {rel}"));
        }
        if rel.ends_with(".mdx") && native.is_none() {
            diagnostics.push(Diagnostic::new(
                "mdx-components",
                &rel,
                "MDX is interpreted as Markdown; component tags are escaped and expressions are not evaluated.",
            ));
        }
        if body.contains("{%") || body.contains("{{") {
            diagnostics.push(Diagnostic::new("template-tags", &rel, "Template/tag directives are not evaluated by the portable renderer."));
        }
        if body.lines().any(|s| ["!!!", "???"].iter().any(|prefix| s.trim_start().starts_with(prefix))) {
            diagnostics.push(Diagnostic::new("markdown-directives", &rel, "Renderer-specific directives are retained as text."));
        }
        let empty = BTreeMap::new();
        let normalized = crate::syntax::normalize(&body, &rel, native.as_ref().map(|n| &n.mdx.components).unwrap_or(&empty), &mut diagnostics)?;
        if normalized.raw_html {
            diagnostics.push(Diagnostic::new(
                "sanitized-html",
                &rel,
                "Raw HTML is sanitized; scripts, styles, forms and unsupported markup can be removed.",
            ));
        }
        if rel.ends_with(".rst") {
            diagnostics.push(Diagnostic::new(
                "rst-subset",
                &rel,
                "Native headings, roles and selected directives are mapped; full reStructuredText grammar is not yet qualified.",
            ));
            if metadata.get("title").is_none()
                && let Some(title) = normalized.markdown.lines().find_map(|l| l.strip_prefix("# "))
            {
                page_title = title.into();
            }
        }
        source_navigation.extend(normalized.navigation);
        for (label, target) in normalized.labels {
            if source_references.insert(label.clone(), target).is_some() {
                return Err(format!("duplicate cross-page label: {label}"));
            }
        }
        pages.push(Page { path: rel, title: page_title, route, metadata, markdown: normalized.markdown, source: file });
    }
    if pages.is_empty() {
        return Err("no Markdown or reStructuredText pages in the selected content directory".into());
    }
    let mut nav = Vec::new();
    let mut navigation_tree = native.as_ref().map(|c| c.navigation.clone()).unwrap_or_default();
    if let Some(v) = configuration.get("navigation").or_else(|| configuration.get("nav")) {
        navigation_tree = crate::navigation::read(v, None);
    }
    let toc = site_root.join("toc.yml");
    access.read(&toc)?;
    if site.engine == Engine::Docfx && toc.is_file() {
        let raw = crate::text(&toc, &repository, access)?;
        let toc: Value = serde_yaml_ng::from_str(&raw).map_err(|e| e.to_string())?;
        navigation_tree = crate::navigation::read(&toc, None);
    }
    if navigation_tree.is_empty() {
        navigation_tree = source_navigation;
    }
    crate::navigation::flatten(&navigation_tree, &mut nav);
    for item in &nav {
        if !pages.iter().any(|p| nav_matches(p, item)) {
            diagnostics.push(Diagnostic::new("navigation-target", &site.config, format!("Navigation target is not a published page: {}", item.page)));
        }
    }
    pages.sort_by(|a, b| {
        let order = |p: &Page| {
            nav.iter()
                .position(|n| nav_matches(p, n))
                .map(|n| n as i64)
                .unwrap_or_else(|| p.metadata.get("sidebar_position").and_then(Value::as_i64).unwrap_or(i64::MAX))
        };
        (order(a), &a.path).cmp(&(order(b), &b.path))
    });
    let symbols = crate::native::symbols_with_page_uids(&pages, native.as_ref().map(|c| c.docfx.symbols.as_slice()).unwrap_or_default())?;
    let mut reference_conf = native.unwrap_or_default();
    reference_conf.docfx.symbols = symbols.clone();
    let mut references = crate::native::references(&reference_conf)?;
    for (label, target) in source_references {
        if references.insert(label.clone(), target.clone()).is_some_and(|previous| previous != target) {
            return Err(format!("conflicting label: {label}"));
        }
    }
    Ok(Project {
        title,
        engine: site.engine,
        pages,
        navigation: nav,
        navigation_tree,
        symbols,
        references,
        locale,
        version,
        diagnostics,
        configuration,
        repository,
        content_root,
        site_root,
    })
}
