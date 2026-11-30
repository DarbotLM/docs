use crate::{Access, Engine, Result};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Debug, Serialize)]
pub struct Site {
    pub engine: Engine,
    pub root: String,
    pub config: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Discovery {
    pub root: String,
    pub sites: Vec<Site>,
    pub markdown_files: usize,
}

pub fn discover(path: &Path, access: &dyn Access) -> Result<Discovery> {
    let root = crate::root(path, access)?;
    let mut sites = Vec::new();
    let mut markdown_files = 0;
    for file in crate::files(&root, access)? {
        let name = file.file_name().and_then(|v| v.to_str()).unwrap_or("");
        if super::project::is_markdown(&file) {
            markdown_files += 1;
        }
        let engine = match name {
            "wingen.json" => Engine::Wingen,
            "docs.json" | "mint.json" => {
                let content = crate::text(&file, &root, access)?;
                let value: serde_json::Value = serde_json::from_str(&content).unwrap_or_default();
                if value.get("navigation").is_none() && value.get("$schema").and_then(|s| s.as_str()).is_none_or(|s| !s.contains("mintlify")) {
                    continue;
                }
                Engine::Mintlify
            }
            "conf.py" => Engine::Sphinx,
            "docfx.json" => Engine::Docfx,
            "Doxyfile" | "doxyfile" | "Doxyfile.in" => Engine::Doxygen,
            "_config.yml" | "_config.yaml" | "_config.toml" => {
                let content = crate::text(&file, &root, access)?;
                if content.contains("source_dir:") || content.contains("hexo") || content.contains("Hexo") { Engine::Hexo } else { Engine::Jekyll }
            }
            n if n.starts_with("mkdocs") && (n.ends_with(".yml") || n.ends_with(".yaml")) => Engine::Mkdocs,
            n if n.starts_with("docusaurus.config.") => Engine::Docusaurus,
            n if n.starts_with("astro.config.") => {
                if !crate::text(&file, &root, access)?.contains("starlight") {
                    continue;
                }
                Engine::Starlight
            }
            _ => continue,
        };
        let rel = file.strip_prefix(&root).map_err(|e| e.to_string())?;
        sites.push(Site { engine, root: crate::relative(rel.parent().unwrap_or(Path::new("")))?, config: crate::relative(rel)? });
    }
    Ok(Discovery { root: root.display().to_string(), sites, markdown_files })
}
