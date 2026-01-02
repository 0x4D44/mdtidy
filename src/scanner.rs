use color_eyre::eyre::{Result, WrapErr};
use std::path::{Path, PathBuf};

/// Reserved Windows device names (case-insensitive)
const RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Check if a filename is a reserved Windows name
pub fn is_reserved_name(name: &str) -> bool {
    let upper = name.to_uppercase();
    // Check stem (handles both exact match and with extension, e.g., "nul.txt")
    let stem = upper.split('.').next().unwrap_or(&upper);
    RESERVED_NAMES.contains(&stem)
}

#[derive(Debug)]
pub struct InvalidFile {
    pub path: PathBuf,
    pub name: String,
}

/// Scan a directory for files with invalid Windows names
pub fn scan_directory(path: &Path, recursive: bool) -> Result<Vec<InvalidFile>> {
    let mut invalid_files = Vec::new();
    scan_directory_inner(path, recursive, &mut invalid_files)?;
    Ok(invalid_files)
}

fn scan_directory_inner(
    path: &Path,
    recursive: bool,
    invalid_files: &mut Vec<InvalidFile>,
) -> Result<()> {
    let entries = std::fs::read_dir(path)
        .wrap_err_with(|| format!("Failed to read directory: {}", path.display()))?;

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                eprintln!("Warning: Failed to read entry in {}: {}", path.display(), e);
                continue;
            }
        };

        let file_name = entry.file_name();
        let name = file_name.to_string_lossy().to_string();
        let entry_path = entry.path();

        // Check if this is a reserved name
        if is_reserved_name(&name) {
            invalid_files.push(InvalidFile {
                path: entry_path.clone(),
                name,
            });
            continue; // Don't recurse into directories with invalid names
        }

        // Recurse into subdirectories
        if recursive
            && let Ok(metadata) = entry.metadata()
            && metadata.is_dir()
            && let Err(e) = scan_directory_inner(&entry_path, recursive, invalid_files)
        {
            eprintln!("Warning: {}", e);
        }
    }

    Ok(())
}

/// Delete a file with an invalid name using Windows API with \\?\ prefix
#[cfg(windows)]
pub fn delete_invalid_file(path: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::DeleteFileW;
    use windows::core::PCWSTR;

    // Convert to absolute path (canonicalize on Windows returns \\?\ prefixed paths)
    let abs_path = std::fs::canonicalize(path)
        .wrap_err_with(|| format!("Failed to get absolute path for: {}", path.display()))?;

    // Convert to wide string (null-terminated)
    let wide: Vec<u16> = abs_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let result = unsafe { DeleteFileW(PCWSTR(wide.as_ptr())) };

    if result.is_ok() {
        Ok(())
    } else {
        // Try removing as directory if file deletion failed
        use windows::Win32::Storage::FileSystem::RemoveDirectoryW;
        let result = unsafe { RemoveDirectoryW(PCWSTR(wide.as_ptr())) };

        if result.is_ok() {
            Ok(())
        } else {
            Err(color_eyre::eyre::eyre!(
                "Failed to delete: {} (error: {:?})",
                path.display(),
                std::io::Error::last_os_error()
            ))
        }
    }
}

#[cfg(not(windows))]
pub fn delete_invalid_file(path: &Path) -> Result<()> {
    std::fs::remove_file(path)
        .or_else(|_| std::fs::remove_dir(path))
        .wrap_err_with(|| format!("Failed to delete: {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reserved_names() {
        assert!(is_reserved_name("nul"));
        assert!(is_reserved_name("NUL"));
        assert!(is_reserved_name("con"));
        assert!(is_reserved_name("CON"));
        assert!(is_reserved_name("prn"));
        assert!(is_reserved_name("aux"));
        assert!(is_reserved_name("com1"));
        assert!(is_reserved_name("COM9"));
        assert!(is_reserved_name("lpt1"));
        assert!(is_reserved_name("LPT9"));
    }

    #[test]
    fn test_reserved_names_with_extension() {
        assert!(is_reserved_name("nul.txt"));
        assert!(is_reserved_name("CON.log"));
        assert!(is_reserved_name("aux.rs"));
    }

    #[test]
    fn test_non_reserved_names() {
        assert!(!is_reserved_name("null"));
        assert!(!is_reserved_name("console"));
        assert!(!is_reserved_name("auxiliary"));
        assert!(!is_reserved_name("com10"));
        assert!(!is_reserved_name("main.rs"));
    }

    #[test]
    fn test_reserved_name_empty_string() {
        assert!(!is_reserved_name(""));
    }

    #[test]
    fn test_reserved_name_just_dot() {
        assert!(!is_reserved_name("."));
        assert!(!is_reserved_name(".."));
    }

    #[test]
    fn test_all_reserved_names() {
        // Test all reserved names from the constant
        for name in RESERVED_NAMES {
            assert!(is_reserved_name(name), "Failed for {}", name);
            assert!(
                is_reserved_name(&name.to_lowercase()),
                "Failed for lowercase {}",
                name
            );
        }
    }

    #[test]
    fn scan_empty_directory() {
        let dir = tempfile::tempdir().unwrap();
        let result = scan_directory(dir.path(), false).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn scan_directory_with_normal_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("normal.txt"), "content").unwrap();
        std::fs::write(dir.path().join("another.rs"), "fn main() {}").unwrap();
        let result = scan_directory(dir.path(), false).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn scan_directory_non_recursive_ignores_subdirs() {
        let dir = tempfile::tempdir().unwrap();
        let subdir = dir.path().join("subdir");
        std::fs::create_dir(&subdir).unwrap();
        std::fs::write(subdir.join("file.txt"), "content").unwrap();

        let result = scan_directory(dir.path(), false).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn scan_directory_recursive_visits_subdirs() {
        let dir = tempfile::tempdir().unwrap();
        let subdir = dir.path().join("subdir");
        std::fs::create_dir(&subdir).unwrap();
        std::fs::write(subdir.join("file.txt"), "content").unwrap();

        // This should complete without error (visits subdir)
        let result = scan_directory(dir.path(), true).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn scan_directory_deeply_nested() {
        let dir = tempfile::tempdir().unwrap();
        let mut current = dir.path().to_path_buf();
        for i in 0..5 {
            current = current.join(format!("level{}", i));
            std::fs::create_dir(&current).unwrap();
        }
        std::fs::write(current.join("deep.txt"), "content").unwrap();

        let result = scan_directory(dir.path(), true).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn scan_nonexistent_directory() {
        let result = scan_directory(Path::new("/nonexistent/path/that/does/not/exist"), false);
        assert!(result.is_err());
    }

    #[test]
    fn delete_file_success() {
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("deleteme.txt");
        std::fs::write(&file_path, "content").unwrap();
        assert!(file_path.exists());

        let result = delete_invalid_file(&file_path);
        assert!(result.is_ok());
        assert!(!file_path.exists());
    }

    #[test]
    fn delete_empty_directory_success() {
        let dir = tempfile::tempdir().unwrap();
        let subdir = dir.path().join("deleteme");
        std::fs::create_dir(&subdir).unwrap();
        assert!(subdir.exists());

        let result = delete_invalid_file(&subdir);
        assert!(result.is_ok());
        assert!(!subdir.exists());
    }

    #[test]
    fn delete_nonexistent_file_fails() {
        let result = delete_invalid_file(Path::new("/nonexistent/file/path"));
        assert!(result.is_err());
    }

    #[test]
    fn invalid_file_struct_fields() {
        let invalid = InvalidFile {
            path: PathBuf::from("/test/path"),
            name: "nul".to_string(),
        };
        assert_eq!(invalid.path, PathBuf::from("/test/path"));
        assert_eq!(invalid.name, "nul");
    }

    #[test]
    fn invalid_file_debug_format() {
        let invalid = InvalidFile {
            path: PathBuf::from("/test"),
            name: "con".to_string(),
        };
        let debug = format!("{:?}", invalid);
        assert!(debug.contains("InvalidFile"));
        assert!(debug.contains("con"));
    }

    #[test]
    fn test_reserved_name_mixed_case() {
        assert!(is_reserved_name("NuL"));
        assert!(is_reserved_name("CoN"));
        assert!(is_reserved_name("AuX"));
        assert!(is_reserved_name("PrN"));
        assert!(is_reserved_name("cOm1"));
        assert!(is_reserved_name("LpT9"));
    }

    #[test]
    fn test_reserved_name_with_multiple_dots() {
        assert!(is_reserved_name("nul.tar.gz"));
        assert!(is_reserved_name("con.backup.txt"));
        assert!(!is_reserved_name("file.nul.txt")); // nul is not the stem
    }

    #[test]
    fn scan_multiple_normal_subdirs() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..3 {
            let subdir = dir.path().join(format!("subdir{}", i));
            std::fs::create_dir(&subdir).unwrap();
            std::fs::write(subdir.join("file.txt"), "content").unwrap();
        }
        let result = scan_directory(dir.path(), true).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn delete_file_with_content() {
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("large.txt");
        std::fs::write(&file_path, "a".repeat(10000)).unwrap();
        assert!(file_path.exists());

        let result = delete_invalid_file(&file_path);
        assert!(result.is_ok());
        assert!(!file_path.exists());
    }
}
