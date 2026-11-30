//! Original Markdown and generated pixels; no external document fixtures.
use super::Repo;
use docs_doc::{Block, InlineObject, StoryRef};
use wingen_docs::{LocalAccess, Output, build};

#[test]
fn document_exports_reopen_with_content_styles_links_tables_and_images() {
    let repo = Repo::new();
    repo.put("index.md", "# Handbook\n\nA **bold** and *italic* introduction.\n\n[Continue](next.md#details) and [External](https://example.com).\n\n- [x] Finished\n- [ ] Pending\n\n| Name | Value |\n| --- | --- |\n| Alpha | Beta |\n\n![Our pixel](pixel.png)\n");
    repo.put("next.md", "# Details\n\nSecond page with `code`.\n\n[Back](index.md#handbook)\n");
    image::RgbImage::from_pixel(2, 2, image::Rgb([25, 80, 160])).save(repo.0.join("pixel.png")).unwrap();
    let project = repo.project();
    for output in [Output::Docx, Output::Odt] {
        let report = build(&project, output, true, &LocalAccess).unwrap();
        let bytes = &report.artifacts[0].bytes;
        let doc = match output {
            Output::Docx => docs_docx::read(bytes).unwrap(),
            _ => docs_formats::odt::import(bytes).unwrap(),
        };
        let text = doc.plain_text(StoryRef::Body);
        for content in ["Handbook", "Details", "Second page", "Alpha", "Beta", "[x]", "[ ]"] {
            assert!(text.contains(content), "{output:?} lost {content}: {text}");
        }
        assert_eq!(doc.core.title, project.title);
        assert!(doc.body.iter().any(|b| matches!(b.as_ref(), Block::Table(_))));
        let paras: Vec<_> = doc.para_paths(StoryRef::Body).into_iter().map(|p| doc.para(StoryRef::Body, &p).unwrap()).collect();
        assert!(paras.iter().flat_map(|p| &p.runs).any(|r| r.props.bold == Some(true)), "{output:?} lost bold");
        assert!(paras.iter().flat_map(|p| &p.runs).any(|r| r.props.italic == Some(true)), "{output:?} lost italic");
        let links: Vec<_> = paras.iter().flat_map(|p| &p.runs).filter_map(|r| r.props.link.as_deref()).collect();
        assert!(links.contains(&"https://example.com"));
        let bookmarks = doc.bookmarks();
        let internal: Vec<_> = links.iter().filter_map(|l| l.strip_prefix('#')).collect();
        assert!(!internal.is_empty(), "{output:?} lost internal links");
        for link in internal {
            let (_, target) = bookmarks.iter().find(|(name, _)| name == link).unwrap_or_else(|| panic!("{output:?} has dangling bookmark {link}"));
            let heading = doc.para(target.story, &target.path).unwrap().plain_text();
            assert!(heading.contains("Handbook") || heading.contains("Details"), "{output:?} bookmark points away from its heading: {heading}");
        }
        let pictures: Vec<_> = paras
            .iter()
            .flat_map(|p| &p.objects)
            .filter_map(|o| match o {
                InlineObject::Image { media, alt, .. } => Some((media, alt)),
                _ => None,
            })
            .collect();
        assert!(!pictures.is_empty(), "{output:?} lost image");
        assert!(pictures.iter().all(|(media, alt)| doc.media.contains_key(*media) && alt.as_str() == "Our pixel"));
    }
}

#[test]
fn document_feature_loss_is_diagnosed_before_strict_output() {
    let repo = Repo::new();
    repo.put("index.md", "# Notes\n\nReference[^note].\n\n[^note]: A useful footnote.\n\n![Invalid image](broken.png)\n\n[Attachment](sample.pdf)\n");
    repo.put("broken.png", "not image bytes");
    repo.put("sample.pdf", "%PDF-1.4\n% synthetic attachment, never parsed\n");
    let project = repo.project();
    for output in [Output::Docx, Output::Odt] {
        assert!(build(&project, output, true, &LocalAccess).is_err());
        let report = build(&project, output, false, &LocalAccess).unwrap();
        assert_eq!(report.status, "partial");
        for code in ["office-image", "office-footnotes", "office-attachment"] {
            assert!(report.diagnostics.iter().any(|d| d.code == code), "missing {code}");
        }
    }
}

#[test]
fn document_import_limits_cannot_report_complete_output() {
    let repo = Repo::new();
    repo.put("index.md", &format!("[Long link](https://example.com/{})\n", "a".repeat(craft_flow::MAX_LINK)));
    let project = repo.project();
    let report = build(&project, Output::Docx, false, &LocalAccess).unwrap();
    assert!(report.diagnostics.iter().any(|d| d.code == "office-import-limit"));
    assert!(build(&project, Output::Docx, true, &LocalAccess).is_err());

    let columns = docs_doc::table::MAX_COLS + 1;
    repo.put("index.md", &format!("|{}\n|{}\n|{}\n", " Header |".repeat(columns), " --- |".repeat(columns), " Cell |".repeat(columns)));
    for output in [Output::Docx, Output::Odt] {
        assert!(build(&repo.project(), output, false, &LocalAccess).unwrap_err().contains("column limit"));
    }
}
