# mdtidy

**mdtidy** is a robust Windows utility designed to clean up files with reserved Windows filenames (e.g., `CON`, `NUL`, `AUX`, `COM1`) that cannot be deleted through standard means. It utilizes low-level Windows APIs to bypass standard name validation checks.

## Project Overview

*   **Language**: Rust (Edition 2024)
*   **Core Logic**: Scans directories (recursively or shallow) for reserved filenames and uses the `\\?\` path prefix with Windows `DeleteFileW` / `RemoveDirectoryW` APIs to remove them.
*   **User Interface**: CLI with colored output, dry-run capabilities, and summary statistics.
*   **Key Dependencies**:
    *   `clap`: Command-line argument parsing.
    *   `windows`: Access to Win32 APIs for file deletion.
    *   `color-eyre` & `owo-colors`: Error handling and terminal styling.

## Architecture

*   **`src/main.rs`**: The application entry point. Handles user interaction, output formatting (colors, headers), and high-level control flow.
*   **`src/cli.rs`**: Defines the command-line interface structure (`Args` struct) and configuration loading logic.
*   **`src/scanner.rs`**: Contains the core business logic:
    *   `scan_directory`: Traverses filesystem to find invalid entries.
    *   `is_reserved_name`: Validates filenames against the reserved list (CON, PRN, AUX, NUL, COMx, LPTx).
    *   `delete_invalid_file`: Executes the platform-specific deletion logic.

## Building and Running

The project follows standard Rust conventions.

*   **Build**:
    ```bash
    cargo build --release
    ```
*   **Run**:
    ```bash
    cargo run -- [OPTIONS] [PATH]
    ```
    *   Example: `cargo run -- -r -n .` (Recursive, dry-run scan of current directory)
*   **Test**:
    ```bash
    cargo test
    ```

## Development Conventions

*   **Code Style**: Idiomatic Rust. Uses `cargo fmt` and `clippy`.
*   **Testing**:
    *   **Unit Tests**: Located within source files (e.g., `src/scanner.rs`) for logic verification.
    *   **Integration Tests**: Located in `tests/` (e.g., `cli_integration.rs`) using `assert_cmd` to verify CLI behavior.
*   **Error Handling**: Uses `color-eyre` for user-friendly error reporting.
*   **Platform Specifics**: Windows-specific logic is guarded with `#[cfg(windows)]`. Cross-platform stubs exist for testing on non-Windows systems.

## Key Files

*   `Cargo.toml`: Project configuration and dependencies.
*   `build.rs`: Custom build script to inject build metadata (timestamp, commit hash).
*   `src/scanner.rs`: The "brain" of the application.
*   `wrk_docs/`: Contains development logs, code reviews, and coverage reports.
