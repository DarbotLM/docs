//! Versioned application contracts. Rust types drive both JSON Schema and deserialization.
//! A valid contract describes intent; it does not certify runtime/framework compatibility.
use crate::Result;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const NAMES: &[&str] =
    &["wingen_docs", "wingen_webdocs", "wingen_mdx", "wingen_wiki", "wingen_docswe", "wingen_templates", "wingen_docfx", "wingen_ddb"];

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub enum Version {
    #[default]
    #[serde(rename = "1")]
    V1,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Contract<T> {
    pub schema_version: Version,
    pub spec: T,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Navigation {
    pub label: String,
    pub page: Option<String>,
    pub children: Vec<Navigation>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Docs {
    pub title: String,
    pub content_dir: String,
    pub exclude: Vec<String>,
    pub navigation: Vec<Navigation>,
    pub webdocs: WebDocs,
    pub mdx: Mdx,
    pub wiki: Wiki,
    pub docswe: DocsWe,
    pub templates: Templates,
    pub docfx: Docfx,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct WebDocs {
    pub base_path: String,
    pub locales: Vec<String>,
    pub versions: Vec<String>,
    pub default_locale: Option<String>,
    pub default_version: Option<String>,
}
impl Default for WebDocs {
    fn default() -> Self {
        Self { base_path: "/".into(), locales: vec![], versions: vec![], default_locale: None, default_version: None }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComponentKind {
    Admonition,
    Tabs,
    Tab,
    Card,
    Cards,
    CodeGroup,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Mdx {
    /// Maps component names to native semantic components. No JavaScript is evaluated.
    pub components: BTreeMap<String, ComponentKind>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Wiki {
    /// Explicit label/UID to content-relative page or page#anchor mappings.
    pub references: BTreeMap<String, String>,
    /// Version-one inventory contracts to merge; no remote downloads.
    pub inventories: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Fsharp,
    Csharp,
    Typescript,
    Powershell,
    Rust,
    Python,
    Cpp,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Toolchain {
    pub language: Language,
    /// Requested compiler/language version, independently of its runtime version.
    pub language_version: Option<String>,
    pub runtime: Option<String>,
    pub runtime_version: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AgentAction {
    Inspect,
    Validate,
    Build,
    Index,
    ProposeEdit,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct DocsWe {
    pub toolchains: Vec<Toolchain>,
    pub source_roots: Vec<String>,
    /// Declared software-expert/workspace capabilities, not permission to execute tools.
    pub agent_actions: Vec<AgentAction>,
    pub examples: Vec<Example>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Example {
    pub id: String,
    pub language: Language,
    pub source: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Templates {
    pub variables: BTreeMap<String, String>,
    pub includes_dir: Option<String>,
    /// Content-relative template files. A layout must contain {{ content }}.
    pub layouts: BTreeMap<String, String>,
    pub defaults: Vec<Defaults>,
    pub collections: Vec<Collection>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Defaults {
    pub path_prefix: String,
    pub values: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    pub name: String,
    pub path_prefix: String,
    pub permalink: Option<String>,
    #[serde(default)]
    pub taxonomy: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Docfx {
    /// Language-independent symbol records; original toolchain metadata needs an importer.
    pub symbols: Vec<Symbol>,
    pub domains: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Symbol {
    pub uid: String,
    pub name: String,
    pub domain: String,
    pub role: String,
    pub target: String,
    pub language: Option<Language>,
    pub signature: Option<String>,
    pub source: Option<SourceLocation>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceLocation {
    pub path: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Ddb {
    pub documents: Vec<DocumentRecord>,
    pub symbols: Vec<Symbol>,
    pub edges: Vec<Edge>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DocumentRecord {
    pub id: String,
    pub path: String,
    pub title: String,
    pub route: String,
    pub locale: Option<String>,
    pub version: Option<String>,
    /// SHA-256 of normalized publishing content; not a hash of the original file bytes.
    pub content_hash: String,
    pub content: String,
    pub taxonomy: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub relation: String,
}

fn normalized<T: for<'de> Deserialize<'de> + Serialize>(value: Value) -> Result<Value> {
    let value: Contract<T> = serde_json::from_value(value).map_err(|e| e.to_string())?;
    serde_json::to_value(value).map_err(|e| e.to_string())
}

pub fn schema(name: &str) -> Result<Value> {
    fn generate<T: JsonSchema>() -> Result<Value> {
        let settings = schemars::generate::SchemaSettings::draft2020_12();
        serde_json::to_value(settings.into_generator().into_root_schema_for::<Contract<T>>()).map_err(|e| e.to_string())
    }
    let mut value = match name {
        "wingen_docs" => generate::<Docs>(),
        "wingen_webdocs" => generate::<WebDocs>(),
        "wingen_mdx" => generate::<Mdx>(),
        "wingen_wiki" => generate::<Wiki>(),
        "wingen_docswe" => generate::<DocsWe>(),
        "wingen_templates" => generate::<Templates>(),
        "wingen_docfx" => generate::<Docfx>(),
        "wingen_ddb" => generate::<Ddb>(),
        _ => return Err(format!("unknown contract {name}")),
    }?;
    value["$id"] = Value::String(format!("urn:wingen:schema:{name}:1"));
    value["title"] = Value::String(name.into());
    Ok(value)
}

pub fn validate(name: &str, value: Value) -> Result<Value> {
    let value = match name {
        "wingen_docs" => normalized::<Docs>(value),
        "wingen_webdocs" => normalized::<WebDocs>(value),
        "wingen_mdx" => normalized::<Mdx>(value),
        "wingen_wiki" => normalized::<Wiki>(value),
        "wingen_docswe" => normalized::<DocsWe>(value),
        "wingen_templates" => normalized::<Templates>(value),
        "wingen_docfx" => normalized::<Docfx>(value),
        "wingen_ddb" => normalized::<Ddb>(value),
        _ => return Err(format!("unknown contract {name}")),
    }?;
    if name == "wingen_docs" {
        docs(&value)?;
    }
    if name == "wingen_ddb" {
        let db: Contract<Ddb> = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
        let mut ids = BTreeSet::new();
        for doc in &db.spec.documents {
            if doc.id.is_empty() || !ids.insert(&doc.id) {
                return Err(format!("duplicate or empty document ID: {}", doc.id));
            }
        }
        for edge in &db.spec.edges {
            if !ids.contains(&edge.from) || !ids.contains(&edge.to) {
                return Err("database edge refers to an absent document".into());
            }
        }
        unique_symbols(&db.spec.symbols)?;
    }
    if name != "wingen_docs" && name != "wingen_ddb" {
        validate_module(name, &value["spec"])?;
    }
    Ok(value)
}

fn unique_symbols(symbols: &[Symbol]) -> Result<()> {
    let mut ids = BTreeSet::new();
    for symbol in symbols {
        if symbol.uid.is_empty() || !ids.insert(&symbol.uid) {
            return Err(format!("duplicate or empty symbol UID: {}", symbol.uid));
        }
        local_target(&symbol.target)?;
        if symbol.name.trim().is_empty() || symbol.domain.trim().is_empty() || symbol.role.trim().is_empty() {
            return Err("symbols require a name, domain and role".into());
        }
        if let Some(source) = &symbol.source {
            local_target(&source.path)?;
            if source.line == 0 || source.column == 0 {
                return Err("source locations use one-based lines and columns".into());
            }
        }
    }
    Ok(())
}

pub(crate) fn local_target(target: &str) -> Result<()> {
    let path = target.split('#').next().unwrap_or(target);
    if path.contains([':', '\\', '?']) {
        return Err(format!("expected a local target: {target}"));
    }
    crate::relative(std::path::Path::new(path))?;
    Ok(())
}

pub(crate) fn docs(value: &Value) -> Result<Docs> {
    let contract: Contract<Docs> = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let doc = contract.spec;
    if doc.title.trim().is_empty() {
        return Err("project title must not be empty".into());
    }
    crate::relative(std::path::Path::new(&doc.content_dir))?;
    fn nav(nodes: &[Navigation], depth: usize) -> Result<()> {
        if depth > 24 {
            return Err("navigation exceeds 24 levels".into());
        }
        for node in nodes {
            if node.label.trim().is_empty() || (node.page.is_none() && node.children.is_empty()) {
                return Err("navigation needs a label and a page or children".into());
            }
            if let Some(page) = &node.page {
                local_target(page)?;
            }
            nav(&node.children, depth + 1)?;
        }
        Ok(())
    }
    nav(&doc.navigation, 0)?;
    let spec = serde_json::to_value(&doc).map_err(|e| e.to_string())?;
    for name in ["webdocs", "mdx", "wiki", "docswe", "templates", "docfx"] {
        validate_module(&format!("wingen_{name}"), &spec[name])?;
    }
    Ok(doc)
}

fn validate_module(name: &str, spec: &Value) -> Result<()> {
    fn parse<T: for<'de> Deserialize<'de>>(value: &Value) -> Result<T> {
        serde_json::from_value(value.clone()).map_err(|e| e.to_string())
    }
    match name {
        "wingen_webdocs" => {
            let web: WebDocs = parse(spec)?;
            editions(&web)?;
        }
        "wingen_wiki" => {
            let wiki: Wiki = parse(spec)?;
            for (label, target) in wiki.references {
                if label.trim().is_empty() {
                    return Err("reference labels must not be empty".into());
                }
                local_target(&target)?;
            }
            for path in wiki.inventories {
                local_target(&path)?;
            }
        }
        "wingen_templates" => {
            let templates: Templates = parse(spec)?;
            if let Some(path) = templates.includes_dir
                && crate::relative(std::path::Path::new(&path))?.is_empty()
            {
                return Err("includes_dir must name a subdirectory".into());
            }
            for path in templates.layouts.values() {
                local_target(path)?;
            }
            for defaults in templates.defaults {
                crate::relative(std::path::Path::new(&defaults.path_prefix))?;
            }
            let mut names = BTreeSet::new();
            for collection in templates.collections {
                if collection.name.trim().is_empty() || !names.insert(collection.name) {
                    return Err("collection names must be nonempty and unique".into());
                }
                crate::relative(std::path::Path::new(&collection.path_prefix))?;
            }
        }
        "wingen_docfx" => {
            let inventory: Docfx = parse(spec)?;
            unique_symbols(&inventory.symbols)?;
            for symbol in &inventory.symbols {
                if !inventory.domains.is_empty() && inventory.domains.get(&symbol.domain).is_none_or(|roles| !roles.contains(&symbol.role)) {
                    return Err(format!("undeclared domain/role for {}", symbol.uid));
                }
            }
        }
        "wingen_docswe" => {
            let swe: DocsWe = parse(spec)?;
            for path in swe.source_roots {
                crate::relative(std::path::Path::new(&path))?;
            }
            let mut names = BTreeSet::new();
            for example in swe.examples {
                if example.id.trim().is_empty() || !names.insert(example.id) {
                    return Err("example IDs must be nonempty and unique".into());
                }
                local_target(&example.source)?;
            }
        }
        "wingen_mdx" => {
            let mdx: Mdx = parse(spec)?;
            for name in mdx.components.keys() {
                if !name.starts_with(char::is_uppercase) || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    return Err("component names must be simple uppercase identifiers".into());
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn editions(web: &WebDocs) -> Result<()> {
    for (items, selected) in [(&web.locales, &web.default_locale), (&web.versions, &web.default_version)] {
        let mut seen = BTreeSet::new();
        for item in items {
            if item.is_empty() || !seen.insert(item) {
                return Err("locale/version names must be nonempty and unique".into());
            }
        }
        if selected.as_ref().is_some_and(|s| !seen.contains(s)) {
            return Err("default locale/version is not declared".into());
        }
    }
    Ok(())
}

pub fn validate_file(name: &str, path: &std::path::Path, access: &dyn crate::Access) -> Result<Value> {
    let parent = crate::root(path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(std::path::Path::new(".")), access)?;
    let text = crate::text(path, &parent, access)?;
    validate(name, serde_json::from_str(&text).map_err(|e| e.to_string())?)
}
