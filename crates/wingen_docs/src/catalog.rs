use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    Wingen,
    Markdown,
    Jekyll,
    Mintlify,
    Docusaurus,
    Starlight,
    Mkdocs,
    Sphinx,
    Hexo,
    Docfx,
    Doxygen,
    Html,
    Ooxml,
    Opendocument,
}

#[derive(Clone, Debug, Serialize)]
pub struct Capability {
    pub engine: Engine,
    pub discovery: bool,
    pub native_content: &'static str,
    pub requires_original_toolchain: &'static str,
}

/// Honest boundaries, exposed unchanged to the CLI and the command registry.
pub fn capabilities() -> Vec<Capability> {
    use Engine::*;
    [
        (Wingen, true, "versioned wingen.json project contracts", "features outside the declared native contract"),
        (
            Markdown,
            true,
            "CommonMark, GFM tables/tasks/strikethrough, footnotes, links and local assets",
            "none for portable wiki, site or HTML deck",
        ),
        (
            Jekyll,
            true,
            "Markdown and YAML front matter; title/source/exclude configuration",
            "Liquid, includes/layouts, collections, Sass and Ruby plugins",
        ),
        (
            Mintlify,
            true,
            "Markdown, front matter and docs.json/mint.json navigation",
            "MDX components, OpenAPI generation, hosted search and authentication",
        ),
        (
            Docusaurus,
            true,
            "Markdown, front matter and conventional docs directory",
            "JS/TS configuration, MDX/React, versioning, plugins and API generation",
        ),
        (Starlight, true, "src/content/docs Markdown and front matter; public assets", "Astro/MDX components, executable configuration and plugins"),
        (
            Mkdocs,
            true,
            "Markdown, docs_dir, site_name, YAML navigation and local assets",
            "Python-Markdown extensions, macros, custom themes and plugins",
        ),
        (
            Sphinx,
            true,
            "Markdown; partial reStructuredText headings, code, notes, roles and toctrees; selected MyST directives",
            "full reStructuredText/MyST grammar, objects.inv, autodoc, executable extensions and builders",
        ),
        (Hexo, true, "Markdown, YAML title/source_dir and front matter", "tag plugins, themes, template engines and generated taxonomy"),
        (Docfx, true, "conceptual Markdown and toc.yml navigation", "managed-reference extraction, xref resolution and templates"),
        (Doxygen, true, "Markdown documentation near Doxyfile", "source extraction, preprocessing, XML generation and graph rendering"),
        (Html, false, "portable HTML generated from the shared project model", "arbitrary website import, CSS/JavaScript application behavior"),
        (
            Ooxml,
            false,
            "project-to-DOCX: headings, formatted text, tables, lists, bookmarks, links and decoded images",
            "PPTX project export, native footnote stories and embedded attachments",
        ),
        (
            Opendocument,
            false,
            "project-to-ODT: headings, formatted text, tables, lists, bookmarks, links and decoded images",
            "ODP project export, native footnote stories and embedded attachments",
        ),
    ]
    .into_iter()
    .map(|(engine, discovery, native_content, requires_original_toolchain)| Capability {
        engine,
        discovery,
        native_content,
        requires_original_toolchain,
    })
    .collect()
}
