use crate::{Access, Diagnostic, Page, Project, Result};
use base64::Engine as _;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Output {
    #[default]
    Wiki,
    Site,
    Deck,
    Docx,
    Odt,
    Ddb,
}

impl Output {
    pub fn is_document(self) -> bool {
        matches!(self, Self::Docx | Self::Odt)
    }
}

#[derive(Clone, Debug)]
pub struct Artifact {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Build {
    pub status: String,
    pub engine: crate::Engine,
    pub output: Output,
    pub pages: usize,
    pub embedded_assets: usize,
    pub diagnostics: Vec<Diagnostic>,
    pub files: Vec<String>,
    #[serde(skip)]
    pub artifacts: Vec<Artifact>,
}

fn escape(text: &str) -> String {
    ammonia::clean_text(text)
}

fn page_id(path: &str) -> String {
    let mut s = String::from("p");
    use std::fmt::Write;
    for b in path.bytes() {
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_') {
                Some(c)
            } else if c.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
}

fn markdown(page: &Page) -> String {
    let mut events: Vec<_> = Parser::new_ext(&page.markdown, options()).collect();
    for event in &mut events {
        if let Event::Html(raw) | Event::InlineHtml(raw) = event
            && page.path.ends_with(".mdx")
            && raw.split('<').skip(1).any(|s| s.trim_start_matches('/').starts_with(char::is_uppercase))
        {
            *event = Event::Text(raw.clone());
        }
    }
    let mut used = BTreeSet::new();
    for i in 0..events.len() {
        if matches!(events[i], Event::Start(Tag::Heading { .. })) {
            let mut title = String::new();
            for e in &events[i + 1..] {
                match e {
                    Event::End(TagEnd::Heading(_)) => break,
                    Event::Text(t) | Event::Code(t) => title.push_str(t),
                    Event::SoftBreak | Event::HardBreak => title.push(' '),
                    _ => {}
                }
            }
            if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
                let base = id.as_deref().map(String::from).unwrap_or_else(|| slug(&title));
                let mut unique = base.clone();
                let mut count = 0usize;
                while !used.insert(unique.clone()) {
                    count += 1;
                    unique = format!("{base}-{count}");
                }
                *id = Some(unique.into());
            }
        }
    }
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());
    html
}

fn sanitizer() -> ammonia::Builder<'static> {
    let mut builder = ammonia::Builder::default();
    builder
        .add_url_schemes(["xref"])
        .add_generic_attributes(["id", "class"])
        .add_tags(["input", "details", "summary"])
        .add_tag_attributes("input", ["type", "checked", "disabled"])
        .add_url_schemes(["data"]);
    builder
}

#[derive(Default, Clone)]
struct References {
    urls: BTreeMap<(String, String), usize>,
    ids: BTreeSet<String>,
}

fn collect(html: &str) -> Result<References> {
    let shared = Arc::new(Mutex::new(References::default()));
    let captured = shared.clone();
    let mut builder = sanitizer();
    builder.attribute_filter(move |_tag, attr, value| {
        if let Ok(mut refs) = captured.lock() {
            if matches!(attr, "src" | "href") {
                *refs.urls.entry((attr.into(), value.into())).or_default() += 1;
            }
            if attr == "id" {
                refs.ids.insert(value.into());
            }
        }
        Some(Cow::Borrowed(value))
    });
    builder.clean(html);
    let result = shared.lock().map_err(|_| "HTML reference collection failed")?.clone();
    Ok(result)
}

fn lexical(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for c in path.components() {
        match c {
            Component::Normal(s) => parts.push(s.to_str()?),
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

fn aliases(pages: &[Page]) -> Result<BTreeMap<String, usize>> {
    let mut paths = BTreeMap::new();
    for (i, page) in pages.iter().enumerate() {
        let stem = page.path.rsplit_once('.').map(|(s, _)| s).unwrap_or(&page.path);
        for key in [page.path.clone(), stem.into(), page.route.clone(), format!("{}.html", page.route)] {
            if paths.insert(key.clone(), i).is_some_and(|previous| previous != i) {
                return Err(format!("ambiguous documentation link alias {key:?}"));
            }
        }
    }
    Ok(paths)
}

fn page_href(page: &Page, fragment: Option<&str>, output: Output) -> String {
    let prefix = page_id(&page.path);
    let id = fragment.filter(|f| !f.is_empty()).map(|f| format!("{prefix}--{f}")).unwrap_or_else(|| prefix.clone());
    if output == Output::Site { format!("{prefix}.html#{id}") } else { format!("#{id}") }
}

struct Context<'a> {
    project: &'a Project,
    access: &'a dyn Access,
    aliases: BTreeMap<String, usize>,
    refs: &'a [References],
    output: Output,
    diagnostics: Vec<Diagnostic>,
    assets: BTreeMap<PathBuf, String>,
    asset_bytes: usize,
    edges: Vec<crate::contracts::Edge>,
}

impl Context<'_> {
    fn diagnostic(&mut self, code: &str, page: &Page, message: String) {
        self.diagnostics.push(Diagnostic::new(code, &page.path, message));
    }

    fn resolve(&mut self, page: &Page, attribute: &str, url: &str) -> Option<String> {
        if let Some(uid) = url.strip_prefix("xref:") {
            if attribute != "href" {
                return None;
            }
            let uid = percent_encoding::percent_decode_str(uid).decode_utf8().ok()?;
            if let Some(target) = self.project.references.get(uid.as_ref()) {
                return self.resolve(page, "href", &format!("/{target}"));
            }
            self.diagnostic("missing-reference", page, format!("Unresolved reference: {uid}"));
            return None;
        }
        let lower = url.trim().to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//") {
            if attribute == "href" {
                return Some(url.into());
            }
            self.diagnostic("remote-asset", page, format!("Remote image is not embedded: {url}"));
            return None;
        }
        if attribute == "href" && lower.starts_with("mailto:") {
            return Some(url.into());
        }
        if lower.starts_with("data:image/") && attribute == "src" {
            return Some(url.into());
        }
        if lower.contains(':') || url.contains('\\') {
            self.diagnostic("unsupported-url", page, format!("URL scheme/path is not supported: {url}"));
            return None;
        }
        let (path, fragment) = url.split_once('#').map(|(p, f)| (p, Some(f))).unwrap_or((url, None));
        let path = path.split('?').next().unwrap_or(path);
        let decoded = match percent_encoding::percent_decode_str(path).decode_utf8() {
            Ok(path) => path,
            Err(_) => {
                self.diagnostic("invalid-url", page, format!("URL is not UTF-8: {url}"));
                return None;
            }
        };
        let fragment = match fragment.map(|s| percent_encoding::percent_decode_str(s).decode_utf8().map(|s| s.into_owned())).transpose() {
            Ok(fragment) => fragment,
            Err(_) => {
                self.diagnostic("invalid-url", page, format!("URL fragment is not UTF-8: {url}"));
                return None;
            }
        };
        if attribute == "href" {
            let lookup = if decoded.is_empty() {
                Some(page.path.clone())
            } else if decoded.starts_with('/') {
                lexical(Path::new(decoded.trim_start_matches('/')))
            } else {
                lexical(&Path::new(&page.path).parent().unwrap_or(Path::new("")).join(decoded.as_ref()))
            };
            let target = lookup.as_ref().and_then(|key| self.aliases.get(key.trim_end_matches('/'))).copied();
            if let Some(i) = target {
                self.edges.push(crate::contracts::Edge { from: page.path.clone(), to: self.project.pages[i].path.clone(), relation: "link".into() });
                if let Some(f) = &fragment
                    && !f.is_empty()
                    && !self.refs[i].ids.contains(f)
                {
                    self.diagnostic("missing-anchor", page, format!("No anchor for link: {url}"));
                }
                return Some(page_href(&self.project.pages[i], fragment.as_deref(), self.output));
            }
        }
        if let Some(data) = self.asset(page, &decoded, attribute == "src") {
            return Some(data);
        }
        self.diagnostic("missing-link", page, format!("Could not resolve local {}: {url}", if attribute == "src" { "image" } else { "link" }));
        None
    }

    fn asset(&mut self, page: &Page, url: &str, image: bool) -> Option<String> {
        let rel = url.trim_start_matches('/');
        let mut candidates = if url.starts_with('/') {
            vec![
                self.project.site_root.join("public").join(rel),
                self.project.site_root.join("static").join(rel),
                self.project.content_root.join(rel),
            ]
        } else {
            vec![page.source.parent()?.join(url)]
        };
        candidates.push(self.project.site_root.join(url.trim_start_matches('/')));
        let mut found = None;
        for candidate in candidates {
            if let Err(e) = self.access.read(&candidate) {
                self.diagnostic("asset-access", page, e);
                return None;
            }
            if candidate.is_file() {
                found = Some(candidate);
                break;
            }
        }
        let path = found?;
        let resolved = path.canonicalize().ok()?;
        if let Err(e) = self.access.read(&resolved) {
            self.diagnostic("asset-access", page, e);
            return None;
        }
        if !resolved.starts_with(&self.project.repository) {
            self.diagnostic("asset-access", page, "Asset leaves the project root".into());
            return None;
        }
        if let Some(data) = self.assets.get(&resolved) {
            return Some(data.clone());
        }
        let ext = resolved.extension()?.to_str()?.to_ascii_lowercase();
        let mime = match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            "avif" => "image/avif",
            "pdf" if !image => "application/pdf",
            _ => return None,
        };
        let bytes = match crate::read(&path, &self.project.repository, self.access) {
            Ok(bytes) => bytes,
            Err(e) => {
                self.diagnostic("asset-access", page, e);
                return None;
            }
        };
        self.asset_bytes += bytes.len();
        if self.asset_bytes > crate::MAX_PROJECT_BYTES {
            self.diagnostic("asset-budget", page, "Embedded assets exceed 64 MiB".into());
            return None;
        }
        let data = format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes));
        self.assets.insert(resolved, data.clone());
        Some(data)
    }

    fn render(&mut self, page: &Page, html: &str, refs: &References) -> Result<String> {
        let mut replacements = BTreeMap::new();
        let mut expanded = html.len();
        for ((attr, url), count) in &refs.urls {
            let replacement = self.resolve(page, attr, url);
            expanded = expanded.saturating_add(replacement.as_ref().map_or(0, String::len).saturating_mul(*count));
            if expanded > 128 * 1024 * 1024 {
                return Err(format!("{}: embedded content exceeds 128 MiB", page.path));
            }
            replacements.insert((attr.clone(), url.clone()), replacement);
        }
        let prefix = page_id(&page.path);
        let mut clean = sanitizer();
        clean.attribute_filter(move |_tag, attr, value| {
            if attr == "id" {
                return Some(Cow::Owned(format!("{prefix}--{value}")));
            }
            if matches!(attr, "src" | "href") {
                return replacements.get(&(attr.into(), value.into())).cloned().flatten().map(Cow::Owned);
            }
            Some(Cow::Borrowed(value))
        });
        Ok(clean.clean(html).to_string())
    }
}

const STYLE: &str = r#"
:root{color-scheme:light dark;--paper:#fff;--ink:#172335;--muted:#52647a;--line:#d8e0ea;--accent:#184fa1;--code:#f0f4f8}
@media(prefers-color-scheme:dark){:root{--paper:#111a28;--ink:#e7edf5;--muted:#b6c3d4;--line:#394a61;--accent:#92c0ff;--code:#1f2c3f}}
*{box-sizing:border-box}html{scroll-padding-top:2rem}body{margin:0;background:var(--paper);color:var(--ink);font:17px/1.65 system-ui,sans-serif}
a{color:var(--accent)}a:focus-visible,summary:focus-visible{outline:3px solid var(--accent);outline-offset:4px}.skip{position:absolute;left:1rem;top:-5rem}.skip:focus{top:1rem;background:var(--paper);padding:1rem;z-index:9}
nav{position:fixed;inset:0 auto 0 0;width:19rem;padding:2rem;overflow:auto;border-right:1px solid var(--line)}nav h1{font-size:1.35rem;line-height:1.3}nav ul{padding:0;list-style:none}nav li{margin:.55rem 0}nav a{text-decoration:none}nav a:hover{text-decoration:underline}
main{max-width:76rem;margin-left:19rem;padding:3rem 5vw}article{margin-bottom:5rem;border-bottom:1px solid var(--line);padding-bottom:3rem;overflow-wrap:anywhere}h1,h2,h3{line-height:1.25}h1{font-size:2.5rem}h2{margin-top:2.2rem}img{max-width:100%;height:auto}pre{overflow:auto;padding:1.2rem;background:var(--code);border-radius:.6rem}code{font-size:.9em;background:var(--code)}pre code{background:none}table{border-collapse:collapse;display:block;overflow:auto}th,td{padding:.5rem .8rem;border:1px solid var(--line)}blockquote{border-left:3px solid var(--accent);margin-left:0;padding-left:1.2rem;color:var(--muted)}.source,.hint{font-size:.8rem;color:var(--muted)}.diagnostics{padding:1rem;border:1px solid var(--line);margin-bottom:2rem}details{margin:1rem 0}summary{cursor:pointer}.deck article{min-height:90vh;scroll-snap-align:start;display:flex;flex-direction:column;justify-content:center}.deck{scroll-snap-type:y proximity}
@media(max-width:850px){nav{position:static;width:auto;border-right:0;border-bottom:1px solid var(--line)}main{margin:0;padding:2rem 1.2rem}h1{font-size:2rem}}
@media print{nav,.skip,.hint{display:none}main{margin:0;padding:0;max-width:none}article{break-before:page;border:0}pre,table,figure{break-inside:avoid}a{color:inherit}.deck article{min-height:0}body{font-size:11pt;color:#111;background:#fff}}
"#;

fn shell(project: &Project, content: &str, output: Output, diagnostics: &[Diagnostic]) -> String {
    let mut nav = String::new();
    let mut shown = BTreeSet::new();
    fn nodes(project: &Project, items: &[crate::contracts::Navigation], output: Output, shown: &mut BTreeSet<String>) -> String {
        let mut html = String::new();
        for item in items {
            let children = nodes(project, &item.children, output, shown);
            let page = item.page.as_ref().and_then(|target| {
                project
                    .pages
                    .iter()
                    .find(|p| crate::project::nav_matches(p, &crate::project::NavItem { label: item.label.clone(), page: target.clone() }))
            });
            let label = if let Some(page) = page {
                shown.insert(page.path.clone());
                format!("<a href=\"{}\">{}</a>", escape(&page_href(page, None, output)), escape(&item.label))
            } else {
                escape(&item.label)
            };
            html.push_str(&format!(
                "<li>{label}{}{}{}</li>",
                if children.is_empty() { "" } else { "<ul>" },
                children,
                if children.is_empty() { "" } else { "</ul>" }
            ));
        }
        html
    }
    nav.push_str(&nodes(project, &project.navigation_tree, output, &mut shown));
    for page in &project.pages {
        if shown.contains(&page.path) {
            continue;
        }
        let label = project
            .navigation
            .iter()
            .find(|n| crate::project::nav_matches(page, n) && n.label != n.page)
            .map(|n| n.label.as_str())
            .unwrap_or(&page.title);
        nav.push_str(&format!("<li><a href=\"{}\">{}</a></li>", escape(&page_href(page, None, output)), escape(label)));
    }
    let notices = if diagnostics.is_empty() {
        String::new()
    } else {
        format!(
            "<details class=\"diagnostics\"><summary>Partial conversion: {} diagnostic(s)</summary><ul>{}</ul></details>",
            diagnostics.len(),
            diagnostics.iter().map(|d| format!("<li><strong>{}</strong>: {}</li>", escape(&d.source), escape(&d.message))).collect::<String>()
        )
    };
    format!(
        r##"<!doctype html><html lang="{}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"><title>{}</title><style>{STYLE}</style></head><body class="{}"><a class="skip" href="#main">Skip to content</a><nav aria-label="Documentation"><h1>{}</h1><p class="hint">Portable documentation · wingen_docs<br>Use your browser's Find to search.</p><ul>{nav}</ul></nav><main id="main">{notices}{content}</main></body></html>"##,
        escape(project.locale.as_deref().unwrap_or("en")),
        escape(&project.title),
        if output == Output::Deck { "deck" } else { "wiki" },
        escape(&project.title)
    )
}

pub fn build(project: &Project, output: Output, strict: bool, access: &dyn Access) -> Result<Build> {
    if project.pages.is_empty() {
        return Err("project contains no pages".into());
    }
    let html: Vec<_> = project.pages.iter().map(markdown).collect();
    let refs: Vec<_> = html.iter().map(|s| collect(s)).collect::<Result<_>>()?;
    let mut context = Context {
        project,
        access,
        aliases: aliases(&project.pages)?,
        refs: &refs,
        output,
        diagnostics: project.diagnostics.clone(),
        assets: BTreeMap::new(),
        asset_bytes: 0,
        edges: vec![],
    };
    let mut articles = Vec::new();
    let mut output_bytes = 0usize;
    for ((page, html), refs) in project.pages.iter().zip(&html).zip(&refs) {
        let body = context.render(page, html, refs)?;
        let title = if body.trim_start().starts_with("<h1 ") || body.trim_start().starts_with("<h1>") {
            String::new()
        } else {
            format!("<h1>{}</h1>", escape(&page.title))
        };
        articles.push(format!(
            "<article id=\"{}\" aria-label=\"{}\"><header>{title}<p class=\"source\">{}</p></header>{body}</article>",
            page_id(&page.path),
            escape(&page.title),
            escape(&page.path)
        ));
        output_bytes += articles.last().map_or(0, String::len);
        if output_bytes > 128 * 1024 * 1024 {
            return Err("generated output exceeds 128 MiB".into());
        }
    }
    let document = if output.is_document() { Some(crate::office::document(project, &articles, &mut context.diagnostics)?) } else { None };
    if strict && !context.diagnostics.is_empty() {
        return Err(format!(
            "strict build refused: {} diagnostic(s); first: {}: {}",
            context.diagnostics.len(),
            context.diagnostics[0].source,
            context.diagnostics[0].message
        ));
    }
    let mut artifacts = Vec::new();
    let mut artifact_bytes = 0usize;
    let mut add = |path: String, bytes: Vec<u8>| -> Result<()> {
        artifact_bytes = artifact_bytes.saturating_add(bytes.len());
        if artifact_bytes > 128 * 1024 * 1024 {
            return Err("generated output exceeds 128 MiB".into());
        }
        artifacts.push(Artifact { path, bytes });
        Ok(())
    };
    if let Some(document) = document {
        let (name, bytes) = crate::office::encode(&document, output)?;
        add(name.into(), bytes)?;
    } else if output == Output::Ddb {
        use sha2::Digest;
        let documents = project
            .pages
            .iter()
            .map(|page| {
                let mut taxonomy = BTreeMap::new();
                let mut keys = vec!["tags", "categories", "collection"];
                if project.engine == crate::Engine::Wingen {
                    for collection in
                        project.configuration.pointer("/spec/templates/collections").and_then(serde_json::Value::as_array).into_iter().flatten()
                    {
                        if collection
                            .get("path_prefix")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|prefix| crate::native::under(&page.path, prefix))
                        {
                            keys.extend(
                                collection
                                    .get("taxonomy")
                                    .and_then(serde_json::Value::as_array)
                                    .into_iter()
                                    .flatten()
                                    .filter_map(serde_json::Value::as_str),
                            );
                        }
                    }
                }
                for key in keys {
                    if let Some(value) = page.metadata.get(key) {
                        let terms = if let Some(s) = value.as_str() {
                            vec![s.to_owned()]
                        } else {
                            value.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect()
                        };
                        taxonomy.insert(key.into(), terms);
                    }
                }
                crate::contracts::DocumentRecord {
                    id: page.path.clone(),
                    path: page.path.clone(),
                    title: page.title.clone(),
                    route: page.route.clone(),
                    locale: project.locale.clone(),
                    version: project.version.clone(),
                    content_hash: sha2::Sha256::digest(page.markdown.as_bytes()).iter().map(|b| format!("{b:02x}")).collect(),
                    content: page.markdown.clone(),
                    taxonomy,
                }
            })
            .collect();
        let data = crate::contracts::Contract {
            schema_version: crate::contracts::Version::V1,
            spec: crate::contracts::Ddb { documents, symbols: project.symbols.clone(), edges: context.edges },
        };
        let bytes = serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > crate::MAX_FILE_BYTES {
            return Err("database snapshot exceeds the 8 MiB contract read limit; select a narrower project".into());
        }
        add("index.ddb.json".into(), bytes)?;
    } else if output == Output::Site {
        for (page, article) in project.pages.iter().zip(&articles) {
            add(format!("{}.html", page_id(&page.path)), shell(project, article, output, &context.diagnostics).into_bytes())?;
        }
        add("index.html".into(), shell(project, &articles[0], output, &context.diagnostics).into_bytes())?;
    } else {
        add("index.html".into(), shell(project, &articles.join("\n"), output, &context.diagnostics).into_bytes())?;
    }
    Ok(Build {
        status: if context.diagnostics.is_empty() { "complete" } else { "partial" }.into(),
        engine: project.engine,
        output,
        pages: project.pages.len(),
        embedded_assets: context.assets.len(),
        diagnostics: context.diagnostics,
        files: artifacts.iter().map(|a| a.path.clone()).collect(),
        artifacts,
    })
}

/// A document or single HTML build writes a new file. A site writes a new directory. Existing output is
/// never overwritten; errors name any partial output so callers cannot report success.
pub fn write(build: &Build, output: &Path, access: &dyn Access) -> Result<()> {
    access.write(output)?;
    if build.output != Output::Site {
        let artifact = build.artifacts.first().ok_or("build contains no artifacts")?;
        return write_new(output, &artifact.bytes, access);
    }
    if output.exists() {
        return Err(format!("output already exists: {}", output.display()));
    }
    for a in &build.artifacts {
        crate::relative(Path::new(&a.path))?;
        access.write(&output.join(&a.path))?;
    }
    std::fs::create_dir(output).map_err(|e| format!("{}: {e}", output.display()))?;
    for a in &build.artifacts {
        if let Err(e) = write_new(&output.join(&a.path), &a.bytes, access) {
            return Err(format!("partial output at {}: {e}", output.display()));
        }
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8], access: &dyn Access) -> Result<()> {
    access.write(path)?;
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(bytes).and_then(|()| file.sync_all()).map_err(|e| format!("partial output at {}: {e}", path.display()))
}
