mod cli;
mod scanner;

use std::io::IsTerminal;

use cli::ColorMode;
use color_eyre::eyre::Result;
use owo_colors::OwoColorize;

fn main() -> Result<()> {
    color_eyre::install()?;
    let config = cli::load_config()?;

    let color = match config.color {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => std::io::stdout().is_terminal(),
    };

    if !config.no_header {
        println!("{}", header_line(color));
    }

    let path = config.path.canonicalize().unwrap_or(config.path.clone());
    println!(
        "Scanning: {}{}",
        path.display(),
        if config.recursive { " (recursive)" } else { "" }
    );

    let invalid_files = scanner::scan_directory(&config.path, config.recursive)?;

    if invalid_files.is_empty() {
        println!("\nNo files with invalid names found.");
        return Ok(());
    }

    println!(
        "\nFound {} file(s) with invalid names:\n",
        invalid_files.len()
    );

    let mut deleted = 0;
    let mut failed = 0;

    for file in &invalid_files {
        let status = if config.dry_run {
            format_dry_run_status(color)
        } else {
            match scanner::delete_invalid_file(&file.path) {
                Ok(()) => {
                    deleted += 1;
                    format_deleted_status(color)
                }
                Err(e) => {
                    failed += 1;
                    eprintln!("  Error: {}", e);
                    format_failed_status(color)
                }
            }
        };

        let name_display = format_invalid_name(&file.name, color);
        println!("{} {} -> {}", status, file.path.display(), name_display);
    }

    println!();
    if config.dry_run {
        println!(
            "Dry run complete. {} file(s) would be deleted.",
            invalid_files.len()
        );
    } else {
        println!("Deleted: {}, Failed: {}", deleted, failed);
    }

    Ok(())
}

fn format_dry_run_status(color: bool) -> String {
    if color {
        format!("[{}]", "DRY RUN".yellow())
    } else {
        "[DRY RUN]".to_string()
    }
}

fn format_deleted_status(color: bool) -> String {
    if color {
        format!("[{}]", "DELETED".green())
    } else {
        "[DELETED]".to_string()
    }
}

fn format_failed_status(color: bool) -> String {
    if color {
        format!("[{}]", "FAILED".red())
    } else {
        "[FAILED]".to_string()
    }
}

fn format_invalid_name(name: &str, color: bool) -> String {
    if color {
        name.red().bold().to_string()
    } else {
        name.to_string()
    }
}

fn header_line(color: bool) -> String {
    let name = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");

    let mut build_bits = vec![build_timestamp().to_string(), build_target().to_string()];
    if build_profile() != "unknown-profile" {
        build_bits.push(format!("profile {}", build_profile()));
    }
    if build_commit() != "unknown-commit" {
        build_bits.push(format!("commit {}", build_commit()));
    }
    let build_meta = build_bits.join(", ");

    if color {
        format!(
            "{} {} ({build_meta})",
            name.bold().cyan(),
            format!("v{version}").bold().cyan()
        )
    } else {
        format!("{name} v{version} ({build_meta})")
    }
}

fn build_timestamp() -> &'static str {
    option_env!("BUILD_TIMESTAMP").unwrap_or("unknown-timestamp")
}

fn build_target() -> &'static str {
    option_env!("BUILD_TARGET").unwrap_or("unknown-target")
}

fn build_profile() -> &'static str {
    option_env!("BUILD_PROFILE").unwrap_or("unknown-profile")
}

fn build_commit() -> &'static str {
    option_env!("BUILD_COMMIT").unwrap_or("unknown-commit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_contains_name_and_version() {
        let header = header_line(false);
        assert!(header.contains(env!("CARGO_PKG_NAME")));
        assert!(header.contains(&format!("v{}", env!("CARGO_PKG_VERSION"))));
    }

    #[test]
    fn header_with_color_contains_ansi_codes() {
        let header = header_line(true);
        // ANSI escape codes start with \x1b[
        assert!(header.contains('\x1b'));
        // Should still contain name and version
        assert!(header.contains(env!("CARGO_PKG_NAME")));
    }

    #[test]
    fn build_timestamp_returns_value() {
        let ts = build_timestamp();
        assert!(!ts.is_empty());
        // Either a real timestamp or the fallback
        assert!(ts.contains('-') || ts == "unknown-timestamp");
    }

    #[test]
    fn build_target_returns_value() {
        let target = build_target();
        assert!(!target.is_empty());
    }

    #[test]
    fn build_profile_returns_value() {
        let profile = build_profile();
        assert!(!profile.is_empty());
    }

    #[test]
    fn build_commit_returns_value() {
        let commit = build_commit();
        assert!(!commit.is_empty());
    }

    #[test]
    fn header_no_color_no_ansi() {
        let header = header_line(false);
        // No ANSI escape codes when color is false
        assert!(!header.contains('\x1b'));
    }

    #[test]
    fn header_contains_build_info() {
        let header = header_line(false);
        // Should contain parentheses with build info
        assert!(header.contains('('));
        assert!(header.contains(')'));
    }

    #[test]
    fn header_color_and_no_color_same_content() {
        let colored = header_line(true);
        let plain = header_line(false);
        // Both should contain the package name
        assert!(colored.contains(env!("CARGO_PKG_NAME")));
        assert!(plain.contains(env!("CARGO_PKG_NAME")));
    }

    #[test]
    fn build_functions_return_static_str() {
        // Ensure the build functions return &'static str (compile-time check)
        let _ts: &'static str = build_timestamp();
        let _target: &'static str = build_target();
        let _profile: &'static str = build_profile();
        let _commit: &'static str = build_commit();
    }

    #[test]
    fn format_dry_run_status_no_color() {
        let status = format_dry_run_status(false);
        assert_eq!(status, "[DRY RUN]");
        assert!(!status.contains('\x1b'));
    }

    #[test]
    fn format_dry_run_status_with_color() {
        let status = format_dry_run_status(true);
        assert!(status.contains("DRY RUN"));
        assert!(status.contains('\x1b'));
    }

    #[test]
    fn format_deleted_status_no_color() {
        let status = format_deleted_status(false);
        assert_eq!(status, "[DELETED]");
        assert!(!status.contains('\x1b'));
    }

    #[test]
    fn format_deleted_status_with_color() {
        let status = format_deleted_status(true);
        assert!(status.contains("DELETED"));
        assert!(status.contains('\x1b'));
    }

    #[test]
    fn format_failed_status_no_color() {
        let status = format_failed_status(false);
        assert_eq!(status, "[FAILED]");
        assert!(!status.contains('\x1b'));
    }

    #[test]
    fn format_failed_status_with_color() {
        let status = format_failed_status(true);
        assert!(status.contains("FAILED"));
        assert!(status.contains('\x1b'));
    }

    #[test]
    fn format_invalid_name_no_color() {
        let name = format_invalid_name("nul", false);
        assert_eq!(name, "nul");
        assert!(!name.contains('\x1b'));
    }

    #[test]
    fn format_invalid_name_with_color() {
        let name = format_invalid_name("nul", true);
        assert!(name.contains("nul"));
        assert!(name.contains('\x1b'));
    }

    #[test]
    fn format_invalid_name_preserves_content() {
        let plain = format_invalid_name("test.txt", false);
        let colored = format_invalid_name("test.txt", true);
        assert_eq!(plain, "test.txt");
        assert!(colored.contains("test.txt"));
    }
}
