//! Original synthetic repositories, written here for behavior tests; no third-party fixtures.
use docs_wingen::{Access, BuildOptions, Engine, LocalAccess, Output, build, discover, load, write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Repo(PathBuf);
impl Repo {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("wingen-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn put(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    fn project(&self) -> docs_wingen::Project {
        load(&self.0, &BuildOptions::default(), &LocalAccess).unwrap()
    }
}
impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn portable_wiki_resolves_nested_links_headings_and_raw_html_assets() {
    let repo = Repo::new();
    repo.put("docs/index.md", "# Welcome\n[Second](guide/next.md#repeat-1)\n[Home](/)\n![Mark](mark.svg)\n<img src=\"mark.svg\" alt=\"Raw mark\">\n<script>alert(1)</script>\n");
    repo.put("docs/guide/next.md", "# Repeat\n# Repeat\n[Back](../index.md#welcome)\n");
    repo.put(
        "docs/mark.svg",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"><rect width=\"8\" height=\"8\" fill=\"blue\"/></svg>",
    );
    let project = repo.project();
    assert!(build(&project, Output::Wiki, true, &LocalAccess).is_err());
    let report = build(&project, Output::Wiki, false, &LocalAccess).unwrap();
    assert!(report.diagnostics.iter().any(|d| d.code == "sanitized-html"));
    let html = std::str::from_utf8(&report.artifacts[0].bytes).unwrap();
    assert!(html.contains("data:image/svg+xml;base64,"));
    assert!(!html.contains("<script"));
    assert!(!html.contains("href=\"guide/next.md"));
    assert!(!html.contains("src=\"mark.svg"));
    for link in html.split("href=\"#").skip(1).map(|s| s.split('"').next().unwrap()) {
        assert!(html.contains(&format!("id=\"{link}\"")), "dangling fragment {link}");
    }
    assert_eq!(report.embedded_assets, 1);
    let out = repo.0.join("wiki.html");
    write(&report, &out, &LocalAccess).unwrap();
    assert!(write(&report, &out, &LocalAccess).is_err());
    assert_eq!(std::fs::read(out).unwrap(), report.artifacts[0].bytes);
}

#[test]
fn configured_content_navigation_and_drafts_are_honored() {
    let repo = Repo::new();
    repo.put("mkdocs.yml", "site_name: Our Handbook\ndocs_dir: manual\nnav:\n  - Start Here: second.md\n  - Overview: index.md\n");
    repo.put("manual/index.md", "---\ntitle: Overview\n---\n# Overview\n");
    repo.put("manual/second.md", "# Second\n");
    repo.put("manual/draft.md", "---\ndraft: true\n---\nUnpublished\n");
    repo.put("README.md", "Not part of the selected site\n");
    let project = repo.project();
    assert_eq!(project.engine, Engine::Mkdocs);
    assert_eq!(project.pages.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["second.md", "index.md"]);
    let report = build(&project, Output::Site, true, &LocalAccess).unwrap();
    let html = std::str::from_utf8(&report.artifacts[0].bytes).unwrap();
    assert!(html.contains(&format!(">{}</a>", ammonia::clean_text("Start Here"))));
    assert!(html.contains(&ammonia::clean_text("Our Handbook")));
    let out = repo.0.join("website");
    write(&report, &out, &LocalAccess).unwrap();
    for artifact in &report.artifacts {
        assert_eq!(std::fs::read(out.join(&artifact.path)).unwrap(), artifact.bytes);
    }
}

#[test]
fn discovery_finds_nested_engines_without_running_configuration() {
    let repo = Repo::new();
    repo.put("one/docs.json", r#"{"navigation":{"pages":["index"]}}"#);
    repo.put("two/astro.config.mjs", "import starlight from '@astrojs/starlight'; throw new Error('must not run');");
    repo.put("three/conf.py", "raise Exception('must not run')");
    repo.put("four/Doxyfile", "INPUT = src");
    repo.put("five/docfx.json", "{}");
    repo.put("six/_config.yml", "source_dir: pages");
    repo.put("seven/docusaurus.config.ts", "throw new Error('must not run');");
    repo.put("eight/mkdocs.yml", "site_name: Test");
    repo.put("nine/_config.yml", "title: Journal");
    let found = discover(&repo.0, &LocalAccess).unwrap();
    for engine in [
        Engine::Mintlify,
        Engine::Starlight,
        Engine::Sphinx,
        Engine::Doxygen,
        Engine::Docfx,
        Engine::Hexo,
        Engine::Docusaurus,
        Engine::Mkdocs,
        Engine::Jekyll,
    ] {
        assert!(found.sites.iter().any(|s| s.engine == engine), "missing {engine:?}");
    }
    assert!(load(&repo.0, &BuildOptions::default(), &LocalAccess).unwrap_err().contains("multiple documentation roots"));
}

#[test]
fn strict_conversion_refuses_loss_and_partial_output_explains_it() {
    let repo = Repo::new();
    repo.put(
        "index.mdx",
        "# Components\n\n<Card title=\"Example\">Body</Card>\n\n![Remote](https://example.invalid/image.png)\n[Missing](missing.md)\n",
    );
    let project = repo.project();
    assert!(build(&project, Output::Wiki, true, &LocalAccess).is_err());
    let report = build(&project, Output::Deck, false, &LocalAccess).unwrap();
    for code in ["mdx-components", "remote-asset", "missing-link"] {
        assert!(report.diagnostics.iter().any(|d| d.code == code));
    }
    let html = std::str::from_utf8(&report.artifacts[0].bytes).unwrap();
    assert!(html.contains("Partial conversion"));
    assert!(html.contains("&lt;Card"));
    assert!(!html.contains("src=\"https://"));
}

struct DenyImage;
impl Access for DenyImage {
    fn read(&self, path: &Path) -> Result<(), String> {
        if path.file_name().is_some_and(|n| n == "private.svg") { Err("denied image".into()) } else { Ok(()) }
    }
    fn write(&self, _: &Path) -> Result<(), String> {
        Err("write denied".into())
    }
}

#[test]
fn policy_is_rechecked_for_assets_and_output() {
    let repo = Repo::new();
    repo.put("index.md", "![Secret](private.svg)");
    repo.put("private.svg", "must never be read");
    let project = repo.project();
    let report = build(&project, Output::Wiki, false, &DenyImage).unwrap();
    assert!(report.diagnostics.iter().any(|d| d.code == "asset-access"));
    assert!(!String::from_utf8_lossy(&report.artifacts[0].bytes).contains("must never be read"));
    let output = repo.0.join("out.html");
    assert!(write(&report, &output, &DenyImage).is_err());
    assert!(!output.exists());
}

#[test]
fn paths_cannot_escape_repository_and_duplicate_routes_are_refused() {
    let repo = Repo::new();
    repo.put("index.md", "# Start");
    let options = BuildOptions { docs_root: Some("../other".into()), ..Default::default() };
    assert!(load(&repo.0, &options, &LocalAccess).is_err());
    repo.put("alias.md", "---\nslug: /\n---\n# Collision");
    assert!(load(&repo.0, &BuildOptions::default(), &LocalAccess).unwrap_err().contains("route collision"));
    repo.put("alias.md", "---\nslug: ../outside\n---\n# Escape");
    assert!(load(&repo.0, &BuildOptions::default(), &LocalAccess).is_err());
}

#[test]
fn jekyll_exclusions_do_not_publish_private_pages() {
    let repo = Repo::new();
    repo.put("_config.yml", "title: Handbook\nexclude:\n - private\n");
    repo.put("index.md", "# Handbook");
    repo.put("private/secret.md", "Not published");
    repo.put("_layouts/default.md", "Not a page");
    let project = repo.project();
    assert!(project.pages.iter().all(|p| p.path == "index.md"));
}

#[test]
fn generated_heading_suffixes_cannot_collide_with_explicit_headings() {
    let repo = Repo::new();
    repo.put("index.md", "# Repeat\n# Repeat\n# Repeat-1\n[Third](#repeat-1-1)\n");
    let report = build(&repo.project(), Output::Wiki, true, &LocalAccess).unwrap();
    let html = String::from_utf8_lossy(&report.artifacts[0].bytes);
    let ids: Vec<_> = html.split(" id=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
    let unique: std::collections::BTreeSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len());
}

#[test]
fn unpublished_navigation_is_reported_and_office_input_is_not_misidentified() {
    let repo = Repo::new();
    repo.put("mkdocs.yml", "nav:\n - Start: index\n - Unpublished: draft.md\n");
    repo.put("docs/index.md", "# Handbook");
    repo.put("docs/draft.md", "---\ndraft: true\n---\nHidden");
    let project = repo.project();
    assert!(project.diagnostics.iter().any(|d| d.code == "navigation-target" && d.message.contains("draft.md")));
    assert!(build(&project, Output::Wiki, true, &LocalAccess).is_err());
    let options = BuildOptions { engine: Some(Engine::Ooxml), ..Default::default() };
    assert!(load(&repo.0, &options, &LocalAccess).is_err());
}

fn workplace() -> docs_wingen::docswe::Identity {
    docs_wingen::docswe::Identity { workspace_id: "ac3.dotone".into(), project_id: "handbook".into() }
}

#[test]
fn docswe_graph_tracks_sections_claims_provenance_and_actionable_tasks() {
    use docs_wingen::docswe::{Entropy, Kind, Relation, scan};
    let repo = Repo::new();
    repo.put("index.md", "---\ndocswe:\n  sources: [specification]\n  claims:\n    - key: api.version\n      value: v1\n  symbols:\n    - name: create_document\n      kind: command\n  artifacts:\n    - path: output/handbook.html\n      source_revision: old\n---\n# Handbook\n## Editing\n[Missing](gone.md)\n[Again](gone.md)\n");
    repo.put("other.md", "---\ndocswe:\n  claims:\n    - key: api.version\n      value: v2\n---\n# Other\n");
    let graph = scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap();
    graph.validate().unwrap();
    for kind in [Kind::Workspace, Kind::Project, Kind::Document, Kind::Section, Kind::Symbol, Kind::Source, Kind::Agent, Kind::Task, Kind::Artifact] {
        assert!(graph.nodes.iter().any(|n| n.kind == kind), "{kind:?}");
    }
    for category in [Entropy::BrokenLink, Entropy::MissingProvenance, Entropy::ConflictingClaim, Entropy::StaleContent] {
        assert!(graph.findings.iter().any(|f| f.category == category), "{category:?}");
    }
    assert_eq!(graph.findings.iter().filter(|f| f.code == "missing-link").count(), 1, "identical diagnostics form one review task");
    assert!(graph.edges.iter().any(|e| e.relation == Relation::AssignedTo));
    let heading = graph.nodes.iter().find(|n| n.kind == Kind::Section && n.label == "Editing").unwrap();
    let range = heading.location.as_ref().unwrap().body_bytes.unwrap();
    assert!(repo.project().pages.iter().find(|p| p.path == "index.md").unwrap().markdown[range[0]..range[1]].contains("Editing"));
    let serialized = serde_json::to_value(&graph).unwrap();
    let repeated = scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap();
    assert_eq!(serialized, serde_json::to_value(repeated).unwrap(), "identical inputs produce stable snapshots");
    assert!(!repo.0.join("output").exists(), "inspection must not publish artifacts");
}

#[test]
fn docswe_baselines_are_scoped_stable_and_sensitive_to_source_edits() {
    use docs_wingen::docswe::{Kind, read_snapshot, scan};
    let repo = Repo::new();
    repo.put("index.md", "---\ndocswe:\n  sources: [requirements]\n---\n# Handbook\n");
    let before = scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap();
    repo.put("baseline.json", &serde_json::to_string_pretty(&before).unwrap());
    let baseline = read_snapshot(&repo.0.join("baseline.json"), &LocalAccess).unwrap();
    let same = scan(&repo.0, &BuildOptions::default(), workplace(), Some(&baseline), &LocalAccess).unwrap();
    assert!(!same.findings.iter().any(|f| f.code == "changed-since-baseline"));
    repo.put("index.md", "---\ndocswe:\n  sources: [updated-requirements]\n---\n# Handbook\n");
    let after = scan(&repo.0, &BuildOptions::default(), workplace(), Some(&baseline), &LocalAccess).unwrap();
    assert!(after.findings.iter().any(|f| f.code == "changed-since-baseline"));
    let document = |graph: &docs_wingen::docswe::Snapshot| graph.nodes.iter().find(|n| n.kind == Kind::Document).unwrap().id.clone();
    assert_eq!(document(&before), document(&after), "document identity does not depend on content");
    let mut other = workplace();
    other.project_id = "another-project".into();
    assert!(scan(&repo.0, &BuildOptions::default(), other, Some(&baseline), &LocalAccess).is_err());
    let mut invalid = serde_json::to_value(&before).unwrap();
    invalid["schema_version"] = serde_json::json!(42);
    repo.put("baseline.json", &serde_json::to_string(&invalid).unwrap());
    assert!(read_snapshot(&repo.0.join("baseline.json"), &LocalAccess).is_err());
    let mut invalid = before;
    invalid.nodes.push(invalid.nodes[0].clone());
    assert!(invalid.validate().is_err());
    let body_revision = after.nodes.iter().find(|n| n.kind == Kind::Document).unwrap().properties["body_revision"].as_str().unwrap();
    repo.put(
        "index.md",
        &format!("---\ndocswe:\n  sources: [requirements]\n  artifacts:\n    - path: output/handbook.html\n      source_revision: {body_revision}\n---\n# Handbook\n"),
    );
    let recorded = scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap();
    assert!(!recorded.findings.iter().any(|f| f.code == "stale-artifact"), "recording provenance must not invalidate its own body revision");
    repo.put("index.md", &std::fs::read_to_string(repo.0.join("index.md")).unwrap().replace("# Handbook", "# Updated handbook"));
    let changed = scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap();
    let stale = changed.findings.iter().find(|f| f.code == "stale-artifact").unwrap();
    assert!(
        changed.nodes.iter().filter(|n| stale.evidence.contains(&n.id)).any(|n| n.properties["artifacts"][0]["source_revision"] == body_revision),
        "the mismatched provenance value remains available in the cited evidence"
    );
}

#[test]
fn docswe_does_not_invent_api_symbols_or_evaluate_untrusted_metadata() {
    use docs_wingen::docswe::{Kind, scan};
    let repo = Repo::new();
    repo.put("index.md", "# API\n\n```python\nraise Exception('not executed')\n```\n");
    let report = scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap();
    assert!(!report.nodes.iter().any(|n| n.kind == Kind::Symbol));
    repo.put("index.md", "---\ndocswe:\n  sources: [https://example.invalid/no-fetch]\n  artifacts:\n    - path: ../outside\n---\n# API\n");
    assert!(scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap_err().contains("artifact path"));
    repo.put("index.md", "---\ndocswe:\n  execute: malicious\n---\n# API\n");
    assert!(scan(&repo.0, &BuildOptions::default(), workplace(), None, &LocalAccess).unwrap_err().contains("invalid docswe metadata"));
}
