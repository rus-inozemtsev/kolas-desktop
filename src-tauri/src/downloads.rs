//! Saving of the files of the tasks to this computer.
//!
//! @see https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Disposition
//! @see https://docs.rs/percent-encoding/latest/percent_encoding/fn.percent_decode_str.html
//! @see https://docs.rs/tauri/latest/tauri/path/struct.PathResolver.html#method.download_dir
//! @see https://ss64.com/mac/open.html

use std::{
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    process::Command,
};

use percent_encoding::percent_decode_str;
use tauri::{AppHandle, Manager};
use ureq::http::Method;

use crate::{api, error::AppError};

/// Name of a file without a name of its own.
const DEFAULT_NAME: &str = "file";

/// Returns the file name from the header of an answer.
///
/// - decodes the name
/// - replaces the characters that separate folders, and the dot at the beginning
fn read_name(header: &str) -> Option<String> {
    let (_, encoded) = header.split_once("filename*=UTF-8''")?;
    let name = percent_decode_str(encoded.split(';').next()?)
        .decode_utf8()
        .ok()?
        .replace(['/', ':', '\0'], "_");
    let name = match name.trim().strip_prefix('.') {
        Some(rest) => format!("_{rest}"),
        None => name.trim().to_owned(),
    };
    (!name.is_empty()).then_some(name)
}

/// Creates a new file in a folder. Adds a number to the name if it is taken.
fn create_file(folder: &Path, name: &str) -> io::Result<(File, PathBuf)> {
    let name = Path::new(name);
    let stem = name.file_stem().unwrap_or_default().to_string_lossy();
    let extension = name
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    let mut number = 0;
    loop {
        let suffix = if number == 0 {
            String::new()
        } else {
            format!(" {number}")
        };
        let path = folder.join(format!("{stem}{suffix}{extension}"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((file, path)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    }
}

/// Saves a file of the service to the folder of the downloads and shows it in the Finder.
///
/// - deletes the file if the download breaks
pub fn save(app: &AppHandle, path: &str) -> Result<(), AppError> {
    let mut answer = api::send(&Method::GET, path, None, &[])?;
    if answer.status() != 200 {
        return Err(AppError::Failed(format!(
            "service status {}",
            answer.status()
        )));
    }
    let name = answer
        .headers()
        .get("content-disposition")
        .and_then(|header| header.to_str().ok())
        .and_then(read_name)
        .unwrap_or_else(|| DEFAULT_NAME.into());
    let folder = app.path().download_dir().map_err(AppError::other)?;
    let (mut file, path) = create_file(&folder, &name).map_err(AppError::other)?;
    if let Err(error) = io::copy(&mut answer.body_mut().as_reader(), &mut file) {
        fs::remove_file(&path).map_err(AppError::other)?;
        return Err(AppError::other(error));
    }
    Command::new("/usr/bin/open")
        .arg("-R")
        .arg(path)
        .status()
        .map_err(AppError::other)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_safe_name() {
        let read = |name: &str| read_name(&format!("attachment; filename*=UTF-8''{name}"));
        assert_eq!(read("a%20b%2Bc+d.txt; a").as_deref(), Some("a b+c+d.txt"));
        assert_eq!(read("..%2F..%2Fevil").as_deref(), Some("_._.._evil"));
        assert_eq!(read(""), None);
    }
}
