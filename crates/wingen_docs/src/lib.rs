//! wingen_docs: repository content stays separate from a word-processing document.
//!
//! Native publishing never runs repository scripts or downloads resources. Engine discovery
//! is distinct from compatibility: an identified site can contain unsupported extensions.
//! See `docs/wingen.md` for the capability contract and native build limits.

mod catalog;
pub mod contracts;
mod discover;
mod native;
mod navigation;
mod office;
mod project;
mod render;
mod syntax;

pub use catalog::{Capability, Engine, capabilities};
pub use discover::{Discovery, Site, discover};
pub use project::{BuildOptions, Diagnostic, Page, Project, load};
pub use render::{Artifact, Build, Output, build, write};

use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub type Result<T> = std::result::Result<T, String>;
pub const MAX_FILES: usize = 20_000;
pub const MAX_DEPTH: usize = 24;
pub const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_PROJECT_BYTES: usize = 64 * 1024 * 1024;

/// The embedding host supplies its automation policy. Called before every filesystem access,
/// including directory enumeration and embedded asset reads; canonical paths are checked too.
pub trait Access {
    fn read(&self, path: &Path) -> Result<()>;
    fn write(&self, path: &Path) -> Result<()>;
}

/// Explicitly unrestricted access for a local CLI or tests, never implicitly used by MCP.
pub struct LocalAccess;
impl Access for LocalAccess {
    fn read(&self, _: &Path) -> Result<()> {
        Ok(())
    }
    fn write(&self, _: &Path) -> Result<()> {
        Ok(())
    }
}

fn root(path: &Path, access: &dyn Access) -> Result<PathBuf> {
    access.read(path)?;
    let path = path.canonicalize().map_err(|e| format!("{}: {e}", path.display()))?;
    access.read(&path)?;
    if !path.is_dir() {
        return Err(format!("not a directory: {}", path.display()));
    }
    Ok(path)
}

fn read(path: &Path, boundary: &Path, access: &dyn Access) -> Result<Vec<u8>> {
    access.read(path)?;
    let resolved = path.canonicalize().map_err(|e| format!("{}: {e}", path.display()))?;
    if !resolved.starts_with(boundary) {
        return Err(format!("file leaves the project root: {}", path.display()));
    }
    access.read(&resolved)?;
    let meta = resolved.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err(format!("not a regular file within the size limit: {}", path.display()));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&resolved).map_err(|e| e.to_string())?.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(format!("file exceeds the size limit: {}", path.display()));
    }
    Ok(bytes)
}

fn text(path: &Path, boundary: &Path, access: &dyn Access) -> Result<String> {
    String::from_utf8(read(path, boundary, access)?).map_err(|_| format!("not UTF-8: {}", path.display()))
}

fn relative(path: &Path) -> Result<String> {
    let mut parts = Vec::new();
    for c in path.components() {
        match c {
            Component::Normal(s) => parts.push(s.to_str().ok_or("project paths must be UTF-8")?),
            Component::CurDir => {}
            _ => return Err(format!("expected a relative path without parent components: {}", path.display())),
        }
    }
    Ok(parts.join("/"))
}

fn files(root: &Path, access: &dyn Access) -> Result<Vec<PathBuf>> {
    let mut todo = vec![(root.to_path_buf(), 0usize)];
    let mut files = Vec::new();
    let mut entries = 0;
    while let Some((dir, depth)) = todo.pop() {
        access.read(&dir)?;
        let canonical = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
        if !canonical.starts_with(root) {
            return Err(format!("directory leaves the project root: {}", dir.display()));
        }
        access.read(&canonical)?;
        for entry in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            entries += 1;
            if entries > MAX_FILES {
                return Err(format!("project exceeds {MAX_FILES} directory entries; select a narrower documentation root"));
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.')
                || matches!(name.as_ref(), "node_modules" | "target" | "vendor" | "venv" | "dist" | "build" | "_build" | "_site" | "site-packages")
            {
                continue;
            }
            access.read(&entry.path())?;
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                if depth >= MAX_DEPTH {
                    return Err(format!("documentation directory exceeds {MAX_DEPTH} levels"));
                }
                todo.push((entry.path(), depth + 1));
            } else if kind.is_file() {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    Ok(files)
}
