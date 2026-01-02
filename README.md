# mdtidy

**mdtidy** is a specialized Windows utility built in Rust designed to find and delete files with reserved system names (like `CON`, `NUL`, `AUX`) that cannot be deleted or renamed using standard Windows Explorer or command prompt tools.

## The Problem

In Windows, certain filenames are reserved for legacy device drivers. These include:
- `CON`, `PRN`, `AUX`, `NUL`
- `COM1` through `COM9`
- `LPT1` through `LPT9`

If a file with one of these names is created (often by accident via scripts, compromised software, or non-Windows tools extracting archives), Windows prevents standard tools from interacting with it. Trying to delete `nul.txt` or `aux` usually results in an "Invalid file handle" or "File not found" error, effectively making the file "undeletable."

## The Solution

**mdtidy** bypasses these high-level Windows API restrictions by:
1.  Scanning directories for these specific reserved patterns.
2.  Using the low-level `\\?\` path prefix syntax (e.g., `\\?\C:\path\to\NUL`).
3.  Invoking the Win32 `DeleteFileW` or `RemoveDirectoryW` APIs directly.

## Features

- **Safe:** Includes a `--dry-run` mode to preview what will be deleted.
- **Recursive:** Can deeply scan directory trees with `--recursive`.
- **Targeted:** Only removes files matching the strict Windows reserved name list.
- **Fast:** Written in Rust for performance and safety.

## Installation

### From Source

Ensure you have [Rust installed](https://rustup.rs/).

```bash
git clone https://github.com/yourusername/mdtidy.git
cd mdtidy
cargo install --path .
```

## Usage

The basic syntax is `mdtidy [OPTIONS] [PATH]`.

### Examples

**1. Scan the current directory (Dry Run):**
It is recommended to run a dry run first to see what matches.
```powershell
mdtidy --dry-run .
```

**2. Delete files in a specific folder:**
```powershell
mdtidy C:\Users\Me\Downloads\CorruptedFolder
```

**3. Recursively clean an entire drive or tree:**
```powershell
mdtidy --recursive --dry-run D:\Data
# If satisfied with the output:
mdtidy --recursive D:\Data
```

### Options

```text
Usage: mdtidy.exe [OPTIONS] [PATH]

Arguments:
  [PATH]  Directory to scan (defaults to current directory) [default: .]

Options:
  -r, --recursive      Recurse into subdirectories
  -n, --dry-run        Dry run - show what would be deleted without deleting
      --color <COLOR>  Color output preference [default: auto] [possible values: auto, always, never]
      --no-header      Suppress header
  -h, --help           Print help
  -V, --version        Print version
```

## Supported Reserved Names

`mdtidy` looks for the following filenames (case-insensitive), with or without extensions (e.g., `NUL` and `nul.txt` are both targeted):

*   `CON`
*   `PRN`
*   `AUX`
*   `NUL`
*   `COM1` - `COM9`
*   `LPT1` - `LPT9`

## Development

### Prerequisites

*   Rust (latest stable)

### Building

```bash
cargo build --release
```

### Testing

```bash
# Run unit tests
car go test

# Run code formatting check
car go fmt -- --check

# Run linter
car go clippy
```

## Disclaimer

**Use with caution.** While `mdtidy` is designed to be safe and specific, it deletes files permanently. Always use `--dry-run` (`-n`) first to verify the files targeting for deletion. The authors are not responsible for any data loss incurred by using this tool.
