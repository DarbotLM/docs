//! Application mapping from resolved publishing content to the existing document codecs.
//! This module writes no files and performs no image/network reads.
use crate::{Diagnostic, Output, Project, Result};
use docs_doc::{Block, Blocks, Document, InlineObject};
use std::collections::BTreeMap;

/// The HTML here is our generated, sanitized HTML, not arbitrary input. Its attribute
/// quoting is normalized by ammonia. Compact anchor names satisfy Word's bookmark limits;
/// headings and article IDs become explicit anchors understood by the shared HTML importer.
fn document_html(articles: &[String]) -> Result<String> {
    let source = articles.join("\n<div style=\"page-break-before:always\"></div>\n");
    let ids = regex::Regex::new(r#"<([a-z][a-z0-9]*)([^>]*?) id="([^"]*)"([^>]*)>"#).map_err(|e| e.to_string())?;
    let mut anchors = BTreeMap::new();
    for cap in ids.captures_iter(&source) {
        let next = anchors.len();
        anchors.entry(cap[3].to_string()).or_insert_with(|| format!("wgen_{next}"));
    }
    let html = ids.replace_all(&source, |cap: &regex::Captures<'_>| {
        let name = anchors.get(&cap[3]).map(String::as_str).unwrap_or("");
        if &cap[1] == "a" {
            format!("<a{} id=\"{name}\"{}>", &cap[2], &cap[4])
        } else {
            format!("<{}{}{}><a id=\"{name}\"></a>", &cap[1], &cap[2], &cap[4])
        }
    });
    let links = regex::Regex::new(r##"href="#([^"]*)""##).map_err(|e| e.to_string())?;
    let html = links.replace_all(&html, |cap: &regex::Captures<'_>| match anchors.get(&cap[1]) {
        Some(name) => format!("href=\"#{name}\""),
        None => cap[0].to_string(),
    });
    let tasks = regex::Regex::new(r#"<input\b[^>]*>"#).map_err(|e| e.to_string())?;
    let html = tasks.replace_all(&html, |cap: &regex::Captures<'_>| if cap[0].contains("checked") { "[x] " } else { "[ ] " });
    let attachments = regex::Regex::new(r#" href="data:[^"]*""#).map_err(|e| e.to_string())?;
    Ok(attachments.replace_all(&html, "").into_owned())
}

/// The HTML importer tolerates oversized structures. Publishing instead refuses source
/// beyond the document model's limits so a complete report cannot hide truncated tables.
fn check_structure(project: &Project) -> Result<()> {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    let mut cells = 0usize;
    for page in &project.pages {
        let (mut depth, mut columns, mut rows) = (0usize, 0usize, 0usize);
        for event in Parser::new_ext(&page.markdown, Options::all()) {
            match event {
                Event::Start(tag) => {
                    depth += 1;
                    if depth > 128 {
                        return Err(format!("{}: document nesting exceeds 128 levels", page.path));
                    }
                    match tag {
                        Tag::Table(alignments) => {
                            columns = alignments.len();
                            rows = 0;
                            if columns > docs_doc::table::MAX_COLS {
                                return Err(format!("{}: table exceeds the document column limit", page.path));
                            }
                        }
                        Tag::TableHead | Tag::TableRow => {
                            rows += 1;
                            cells += columns;
                            if rows > docs_doc::table::MAX_ROWS || cells > craft_flow::MAX_TABLE_CELLS {
                                return Err(format!("{}: tables exceed the document row or cell budget", page.path));
                            }
                        }
                        _ => {}
                    }
                }
                Event::End(tag) => {
                    depth = depth.saturating_sub(1);
                    if tag == TagEnd::Table {
                        columns = 0;
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn images(blocks: &Blocks) -> usize {
    blocks
        .iter()
        .map(|block| match block.as_ref() {
            Block::Para(p) => p.objects.iter().filter(|o| matches!(o, InlineObject::Image { .. })).count(),
            Block::Table(t) => t.rows.iter().flat_map(|r| &r.cells).map(|c| images(&c.blocks)).sum(),
        })
        .sum()
}

pub(crate) fn document(project: &Project, articles: &[String], diagnostics: &mut Vec<Diagnostic>) -> Result<Document> {
    check_structure(project)?;
    let html = document_html(articles)?;
    let mut doc = docs_docx::from_shared_model(craft_html::doc::import(&html)).map_err(|e| e.to_string())?;
    doc.core.title = project.title.clone();
    doc.core.description = "Generated from repository documentation by wingen_docs".into();
    if articles.iter().any(|article| article.contains("href=\"data:")) {
        diagnostics.push(Diagnostic::new(
            "office-attachment",
            "project",
            "Linked local attachments retain their label; native document attachment embedding is not yet supported.",
        ));
    }
    for dropped in [
        craft_flow::Dropped::Font,
        craft_flow::Dropped::Link,
        craft_flow::Dropped::RunStrings,
        craft_flow::Dropped::StyleName,
        craft_flow::Dropped::Spaces,
        craft_flow::Dropped::TableCells,
    ] {
        if dropped.reported() {
            diagnostics.push(Diagnostic::new(
                "office-import-limit",
                "project",
                format!("The document importer reached its {dropped:?} limit; some content or formatting was omitted."),
            ));
        }
    }
    let expected_images = html.matches("<img ").count();
    if images(&doc.body) != expected_images {
        diagnostics.push(Diagnostic::new(
            "office-image",
            "project",
            "Some embedded images could not be decoded by the document importer; their alternative text may be retained.",
        ));
    }
    for page in &project.pages {
        if pulldown_cmark::Parser::new_ext(&page.markdown, pulldown_cmark::Options::ENABLE_FOOTNOTES)
            .any(|e| matches!(e, pulldown_cmark::Event::FootnoteReference(_)))
        {
            diagnostics.push(Diagnostic::new(
                "office-footnotes",
                &page.path,
                "Footnotes retain linked reference text; native document footnote stories are not yet mapped.",
            ));
        }
    }
    Ok(doc)
}

pub(crate) fn encode(doc: &Document, output: Output) -> Result<(&'static str, Vec<u8>)> {
    match output {
        Output::Docx => Ok(("document.docx", docs_docx::write(doc).map_err(|e| e.to_string())?)),
        Output::Odt => Ok(("document.odt", docs_formats::odt::export(doc)?)),
        _ => Err("not a document output".into()),
    }
}
