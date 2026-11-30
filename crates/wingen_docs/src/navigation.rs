use crate::contracts::Navigation;
use serde_json::Value;

/// Read declarative navigation without evaluating framework configuration or components.
pub(crate) fn read(value: &Value, label: Option<&str>) -> Vec<Navigation> {
    match value {
        Value::String(s) => vec![Navigation { label: label.unwrap_or(s).into(), page: Some(s.clone()), children: vec![] }],
        Value::Array(values) => {
            let children: Vec<_> = values.iter().flat_map(|v| read(v, None)).collect();
            if let Some(label) = label { vec![Navigation { label: label.into(), page: None, children }] } else { children }
        }
        Value::Object(map) => {
            let keys = ["items", "pages", "groups", "tabs", "dropdowns", "anchors", "languages", "versions"];
            let children: Vec<_> = keys.iter().filter_map(|k| map.get(*k)).flat_map(|v| read(v, None)).collect();
            let title = ["name", "group", "tab", "label", "version", "language"].iter().find_map(|k| map.get(*k)?.as_str()).or(label);
            if let Some(href) = map.get("href").and_then(Value::as_str) {
                vec![Navigation { label: title.unwrap_or(href).into(), page: Some(href.into()), children }]
            } else if keys.iter().any(|k| map.contains_key(*k)) {
                if let Some(title) = title { vec![Navigation { label: title.into(), page: None, children }] } else { children }
            } else {
                map.iter().flat_map(|(k, v)| read(v, Some(k))).collect()
            }
        }
        _ => vec![],
    }
}

pub(crate) fn flatten(nodes: &[Navigation], items: &mut Vec<crate::project::NavItem>) {
    for node in nodes {
        if let Some(page) = &node.page {
            items.push(crate::project::NavItem { label: node.label.clone(), page: page.clone() });
        }
        flatten(&node.children, items);
    }
}
