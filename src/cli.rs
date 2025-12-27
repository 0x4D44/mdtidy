use clap::{Parser, ValueEnum};
use color_eyre::eyre::Result;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "mdtidy",
    version,
    about = "Delete files with invalid Windows names (nul, con, aux, etc.)",
    long_about = "Scans directories for files with reserved Windows names and deletes them.\n\n\
                  Reserved names include: CON, PRN, AUX, NUL, COM1-COM9, LPT1-LPT9.\n\
                  Uses \\\\?\\ prefix paths to bypass Windows name validation."
)]
pub struct Args {
    /// Directory to scan (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Recurse into subdirectories
    #[arg(short, long)]
    pub recursive: bool,

    /// Dry run - show what would be deleted without deleting
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Color output preference
    #[arg(long = "color", default_value_t = ColorMode::Auto, value_enum)]
    pub color: ColorMode,

    /// Suppress header
    #[arg(long = "no-header")]
    pub no_header: bool,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, ValueEnum)]
pub enum ColorMode {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub path: PathBuf,
    pub recursive: bool,
    pub dry_run: bool,
    pub color: ColorMode,
    pub no_header: bool,
}

pub fn load_config() -> Result<Config> {
    let args = Args::parse();
    Ok(Config {
        path: args.path,
        recursive: args.recursive,
        dry_run: args.dry_run,
        color: args.color,
        no_header: args.no_header,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory as _;

    #[test]
    fn help_mentions_options() {
        let mut cmd = Args::command();
        let help = cmd.render_long_help().to_string();
        assert!(help.contains("--recursive"));
        assert!(help.contains("--dry-run"));
        assert!(help.contains("--color"));
    }

    #[test]
    fn defaults_match_expectations() {
        let args = Args::try_parse_from(["mdtidy"]).unwrap();
        assert_eq!(args.color, ColorMode::Auto);
        assert!(!args.recursive);
        assert!(!args.dry_run);
        assert!(!args.no_header);
        assert_eq!(args.path, PathBuf::from("."));
    }

    #[test]
    fn parse_recursive_short_flag() {
        let args = Args::try_parse_from(["mdtidy", "-r"]).unwrap();
        assert!(args.recursive);
    }

    #[test]
    fn parse_recursive_long_flag() {
        let args = Args::try_parse_from(["mdtidy", "--recursive"]).unwrap();
        assert!(args.recursive);
    }

    #[test]
    fn parse_dry_run_short_flag() {
        let args = Args::try_parse_from(["mdtidy", "-n"]).unwrap();
        assert!(args.dry_run);
    }

    #[test]
    fn parse_dry_run_long_flag() {
        let args = Args::try_parse_from(["mdtidy", "--dry-run"]).unwrap();
        assert!(args.dry_run);
    }

    #[test]
    fn parse_color_always() {
        let args = Args::try_parse_from(["mdtidy", "--color=always"]).unwrap();
        assert_eq!(args.color, ColorMode::Always);
    }

    #[test]
    fn parse_color_never() {
        let args = Args::try_parse_from(["mdtidy", "--color=never"]).unwrap();
        assert_eq!(args.color, ColorMode::Never);
    }

    #[test]
    fn parse_color_auto() {
        let args = Args::try_parse_from(["mdtidy", "--color=auto"]).unwrap();
        assert_eq!(args.color, ColorMode::Auto);
    }

    #[test]
    fn parse_no_header_flag() {
        let args = Args::try_parse_from(["mdtidy", "--no-header"]).unwrap();
        assert!(args.no_header);
    }

    #[test]
    fn parse_custom_path() {
        let args = Args::try_parse_from(["mdtidy", "/some/path"]).unwrap();
        assert_eq!(args.path, PathBuf::from("/some/path"));
    }

    #[test]
    fn parse_multiple_flags() {
        let args = Args::try_parse_from(["mdtidy", "-r", "-n", "--no-header", "/tmp"]).unwrap();
        assert!(args.recursive);
        assert!(args.dry_run);
        assert!(args.no_header);
        assert_eq!(args.path, PathBuf::from("/tmp"));
    }

    #[test]
    fn color_mode_variants() {
        // Test that all ColorMode variants exist and are distinct
        assert_ne!(ColorMode::Auto, ColorMode::Always);
        assert_ne!(ColorMode::Auto, ColorMode::Never);
        assert_ne!(ColorMode::Always, ColorMode::Never);
    }
}
