//! LaTeX (`.tex`) import and export via `craft-latex`.

use docs_doc::{Document, SectionProps};

pub use craft_latex::{escape_text, latex_to_linear, linear_to_latex};

pub fn import(bytes: &[u8]) -> Document {
    docs_docx::from_shared_model(craft_latex::import(bytes)).unwrap_or_default()
}

pub fn import_on(bytes: &[u8], page: &SectionProps) -> Document {
    let mut d = import(bytes);
    d.last_section = page.clone();
    d
}

pub fn parse(text: &str) -> craft_flow::Flow {
    craft_latex::parse(text)
}

pub fn export(doc: &Document) -> String {
    match docs_docx::to_shared_model(doc) {
        Ok(shared) => {
            let tex = craft_latex::export(&shared);
            // Only replace the codec's generated banner, never document content.
            match tex.split_once('\n') {
                Some((banner, body)) if banner.starts_with("% Written by ") => {
                    format!("% Written by docs (https://github.com/DarbotLM/docs).\n{body}")
                }
                _ => tex,
            }
        }
        Err(_) => String::new(),
    }
}
