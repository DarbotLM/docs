//! Regenerate the public contracts from the same types used by the native validator.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args_os().nth(1).ok_or("expected destination directory")?;
    let directory = std::path::Path::new(&directory);
    std::fs::create_dir_all(directory)?;
    for name in wingen_docs::contracts::NAMES {
        let schema = wingen_docs::contracts::schema(name)?;
        std::fs::write(directory.join(format!("{name}.schema.json")), format!("{}\n", serde_json::to_string_pretty(&schema)?))?;
    }
    Ok(())
}
