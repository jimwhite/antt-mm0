use crate::error::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let metadata = fs::metadata(path)
        .map_err(|e| Error::malformed(format!("cannot read {}: {e}", path.display())))?;
    if metadata.len() > limit as u64 {
        return Err(Error::resource(format!(
            "{} exceeds {limit} byte input limit",
            path.display()
        )));
    }
    fs::read(path).map_err(|e| Error::malformed(format!("cannot read {}: {e}", path.display())))
}

pub fn fresh_directory(path: &Path) -> Result<()> {
    if path.exists() {
        return Err(Error::invalid(format!(
            "refusing to reuse existing output {}",
            path.display()
        )));
    }
    fs::create_dir(path)
        .map_err(|e| Error::internal(format!("cannot create {}: {e}", path.display())))
}

pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                Error::invalid(format!(
                    "refusing to overwrite existing output {}",
                    path.display()
                ))
            } else {
                Error::internal(format!("cannot create {}: {e}", path.display()))
            }
        })?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

pub fn temporary_path(output: &Path) -> Result<PathBuf> {
    let parent = output.parent().unwrap_or_else(|| Path::new("."));
    let name = output
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::invalid("output path has no UTF-8 file name"))?;
    Ok(parent.join(format!(".{name}.antt-mm0-{}.tmp", std::process::id())))
}

pub fn remove_if_exists(path: &Path) {
    if path.is_dir() {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}
