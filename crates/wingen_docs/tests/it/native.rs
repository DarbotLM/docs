//! Original contract and source fixtures for public publishing behavior.
use super::Repo;
use serde_json::json;
use wingen_docs::{BuildOptions, Engine, LocalAccess, Output, build, contracts, load};

fn manifest(repo: &Repo, spec: serde_json::Value) {
    repo.put("wingen.json", &json!({"schema_version":"1","spec":spec}).to_string());
}

#[test]
fn contracts_reject_unknown_fields_versions_and_broken_database_relations() {
    assert!(contracts::validate("wingen_docs", json!({"schema_version":"2","spec":{"title":"Wrong"}})).is_err());
    assert!(contracts::validate("wingen_docs", json!({"schema_version":"1","spec":{"title":"Wrong","typo":true}})).is_err());
    assert!(
        contracts::validate("wingen_ddb", json!({"schema_version":"1","spec":{"edges":[{"from":"missing","to":"absent","relation":"link"}]}}))
            .is_err()
    );
    assert!(
        contracts::validate("wingen_docs", json!({"schema_version":"1","spec":{"title":"Wrong","webdocs":{"locales":["en"],"default_locale":"fr"}}}))
            .is_err()
    );
    for name in contracts::NAMES {
        let schema = contracts::schema(name).unwrap();
        assert!(schema["properties"]["spec"].is_object());
        assert_eq!(schema["additionalProperties"], false);
    }
    assert!(contracts::validate("wingen_webdocs", json!({"schema_version":"1","spec":{"default_locale":"undeclared"}})).is_err());
    assert!(contracts::validate("wingen_templates", json!({"schema_version":"1","spec":{"includes_dir":""}})).is_err());
    assert!(contracts::validate("wingen_docfx", json!({"schema_version":"1","spec":{"domains":{"net":["type"]},"symbols":[{"uid":"A","name":"A","domain":"net","role":"method","target":"api.md"}]}})).is_err());
}

#[test]
fn native_project_shares_navigation_references_templates_and_database_across_outputs() {
    let repo = Repo::new();
    manifest(
        &repo,
        json!({"title":"Native handbook","content_dir":"docs",
        "navigation":[{"label":"Learn","children":[{"label":"Start","page":"index.md"},{"label":"API","page":"api.md"}]}],
        "templates":{"includes_dir":"_parts","variables":{"product":"Native SDK"},"defaults":[{"path_prefix":"","values":{"tags":["guide"]}}]},
        "wiki":{"inventories":["symbols.json"]}}),
    );
    repo.put("symbols.json",&json!({"schema_version":"1","spec":{"symbols":[{"uid":"Example.Type","name":"Example Type","domain":"net","role":"type","target":"api.md#type"}]}}).to_string());
    repo.put(
        "docs/index.md",
        "# {{ product }}\n\n{% include intro.md %}\n\n```{note}\nA useful note.\n```\n\nSee {net:type}`Example.Type` and {ref}`configuration`.\n",
    );
    repo.put("docs/_parts/intro.md", "Shared introduction.\n");
    repo.put("docs/api.md", "(configuration)=\n# API\n\n## Type\n\n[Back](index.md)\n");
    let project = repo.project();
    assert_eq!(project.engine, Engine::Wingen);
    assert_eq!(project.pages.len(), 2);
    assert!(project.pages[0].markdown.contains("Shared introduction"));
    assert!(!project.pages.iter().any(|p| p.path.starts_with("_parts")));
    for output in [Output::Wiki, Output::Site, Output::Deck, Output::Docx, Output::Odt, Output::Ddb] {
        let result = build(&project, output, true, &LocalAccess).unwrap();
        assert!(!result.artifacts.is_empty());
        if output == Output::Wiki {
            let html = String::from_utf8_lossy(&result.artifacts[0].bytes);
            assert!(html.contains("Learn<ul>"));
            assert!(!html.contains("xref:"));
        }
        if output == Output::Ddb {
            let data: serde_json::Value = serde_json::from_slice(&result.artifacts[0].bytes).unwrap();
            let validated = contracts::validate("wingen_ddb", data).unwrap();
            let db: contracts::Contract<contracts::Ddb> = serde_json::from_value(validated).unwrap();
            assert!(db.spec.edges.iter().any(|e| e.from == "index.md" && e.to == "api.md"));
            assert!(db.spec.documents.iter().all(|d| d.content_hash.len() == 64 && d.taxonomy["tags"].contains(&"guide".into())));
        }
    }
}

#[test]
fn editions_collections_layouts_and_component_mappings_change_native_output() {
    let repo = Repo::new();
    manifest(
        &repo,
        json!({"title":"Editions","content_dir":"docs",
        "webdocs":{"locales":["en","fr"],"default_locale":"en","versions":["v1","v2"],"default_version":"v2"},
        "mdx":{"components":{"Card":"card"}},
        "templates":{"layouts":{"page":"layout.md"},"collections":[{"name":"news","path_prefix":"posts","permalink":"/:collection/:slug/"}],"defaults":[{"path_prefix":"posts","values":{"layout":"page","locale":"en","version":"v2"}}]}}),
    );
    repo.put("docs/layout.md", "{{ content }}\n\nShared footer.\n");
    repo.put("docs/posts/start.mdx", "# Start\n\n<Card title=\"Guide\" href=\"/guide.md\">\nUseful content.\n</Card>\n");
    repo.put("docs/guide.md", "# Guide\n");
    repo.put("docs/french.md", "---\nlocale: fr\nversion: v2\nslug: news/start\n---\n# Francais\n");
    let en = repo.project();
    assert!(!en.pages.iter().any(|p| p.path == "french.md"));
    let post = en.pages.iter().find(|p| p.path.ends_with("start.mdx")).unwrap();
    assert_eq!(post.route, "news/start");
    assert!(post.markdown.contains("Shared footer"));
    assert!(post.markdown.contains("[Guide](/guide.md)"));
    build(&en, Output::Wiki, true, &LocalAccess).unwrap();
    let fr = load(&repo.0, &BuildOptions { locale: Some("fr".into()), ..Default::default() }, &LocalAccess).unwrap();
    assert!(fr.pages.iter().any(|p| p.path == "french.md"));
    assert!(!fr.pages.iter().any(|p| p.path.ends_with("start.mdx")));
    assert!(load(&repo.0, &BuildOptions { version: Some("unknown".into()), ..Default::default() }, &LocalAccess).is_err());
}

#[test]
fn includes_are_confined_cycles_fail_and_code_examples_remain_literal() {
    let repo = Repo::new();
    manifest(&repo, json!({"title":"Includes","templates":{"includes_dir":"parts"}}));
    repo.put("index.md", "# Start\n\n````text\n```\n{% include absent.md %}\n````\n\n{% include a.md %}\n");
    repo.put("parts/a.md", "{% include a.md %}\n");
    assert!(load(&repo.0, &BuildOptions::default(), &LocalAccess).unwrap_err().contains("cyclic"));
    repo.put("parts/a.md", "Included.\n");
    assert!(repo.project().pages[0].markdown.contains("{% include absent.md %}"));
    struct Deny;
    impl wingen_docs::Access for Deny {
        fn read(&self, path: &std::path::Path) -> Result<(), String> {
            if path.file_name().is_some_and(|s| s == "a.md") { Err("denied include".into()) } else { Ok(()) }
        }
        fn write(&self, _: &std::path::Path) -> Result<(), String> {
            Ok(())
        }
    }
    assert!(load(&repo.0, &BuildOptions::default(), &Deny).unwrap_err().contains("denied include"));
}

#[test]
fn rst_toctrees_and_roles_are_mapped_without_claiming_full_grammar() {
    let repo = Repo::new();
    manifest(&repo, json!({"title":"RST"}));
    repo.put(
        "index.rst",
        "Guide\n=====\n\n.. toctree::\n   :caption: Handbook\n\n   next\n\n.. note::\n\n   Important instructions.\n\nSee :ref:`target`.\n",
    );
    repo.put("next.rst", ".. _target:\n\nDetails\n=======\n\nA paragraph.\n");
    let project = repo.project();
    assert!(project.navigation_tree.iter().any(|n| n.label == "Handbook"));
    let report = build(&project, Output::Wiki, false, &LocalAccess).unwrap();
    assert!(report.diagnostics.iter().any(|d| d.code == "rst-subset"));
    assert!(!report.diagnostics.iter().any(|d| d.code == "missing-reference" || d.code == "missing-link"));
    assert!(String::from_utf8_lossy(&report.artifacts[0].bytes).contains("Important instructions"));
    assert!(build(&project, Output::Wiki, true, &LocalAccess).is_err());
}
