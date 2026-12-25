//! Replace settings files without exposing partly written content.

use crate::trace::{exit, trace};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Write a file through a temporary sibling, following an existing symlink.
/// Parameters: path - destination; text - content; mode - permission bits, or
/// None to keep the current file's permissions.
/// Returns: None or an error naming the destination.
pub(crate) fn write_text(path: &Path, text: &str, mode: Option<u32>) -> Result<(), String> {
    trace!("path={path:?} text=<redacted file content> mode={mode:?}");
    let target = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mode = mode.or_else(|| fs::metadata(&target).ok().map(|meta| meta.permissions().mode()));
    exit(replace(&target, mode, |temporary| fs::write(temporary, text)))
}

/// Install an executable even while the previous copy is running.
/// Parameters: source - built program; path - installed program.
/// Returns: None or an error naming the destination.
pub(crate) fn install_program(source: &Path, path: &Path) -> Result<(), String> {
    trace!("source={source:?} path={path:?}");
    exit(replace(path, Some(0o755), |temporary| fs::copy(source, temporary).map(|_| ())))
}

/// Fill a temporary sibling and rename it over the destination.
/// Parameters: path - destination; mode - optional permission bits; fill -
/// writes the temporary file.
/// Returns: None or an error naming the destination.
fn replace(path: &Path, mode: Option<u32>, fill: impl Fn(&Path) -> std::io::Result<()>) -> Result<(), String> {
    trace!("path={path:?} mode={mode:?} fill=<redacted function>");
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let temporary = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let result = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fill(&temporary))
        .and_then(|()| mode.map_or(Ok(()), |bits| fs::set_permissions(&temporary, fs::Permissions::from_mode(bits))))
        .and_then(|()| fs::rename(&temporary, path));
    let result = result.map_err(|err| {
        let _ = fs::remove_file(&temporary);
        format!("cannot write {}: {err}", path.display())
    });
    exit(result)
}
