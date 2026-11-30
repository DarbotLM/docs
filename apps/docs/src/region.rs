//! The system region new documents follow (#838): the paper File › New starts on, the default
//! measurement unit and the decimal separator.
//!
//! `DOCS_REGION` names a region outright; otherwise it is the system's regional format,
//! read once for desktop and web by [`docs_ui_egui::i18n::system_region`].

/// The system region.
pub fn system() -> docs_engine::Region {
    let named = std::env::var("DOCS_REGION").ok().filter(|v| !v.trim().is_empty());
    // Runs without preferences (agents' and screenshot runs) behave the same on every machine:
    // en-US unless `DOCS_REGION` says otherwise.
    if std::env::var_os("DOCS_NO_PREFS").is_some() && named.is_none() {
        return docs_engine::Region::default();
    }
    if let Some(tag) = named {
        return docs_engine::Region::from_tag(&tag);
    }
    docs_ui_egui::i18n::system_region()
}
