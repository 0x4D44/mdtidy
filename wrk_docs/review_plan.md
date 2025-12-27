# mdtidy Code Review Plan

## Repository Overview

**Project**: mdtidy - A Windows utility to delete files with reserved/invalid names (nul, con, aux, etc.)
**Language**: Rust (Edition 2024)
**Version**: 1.0.0

## Files to Review

| File | Lines | Purpose |
|------|-------|---------|
| Cargo.toml | 24 | Build configuration, dependencies |
| build.rs | 40 | Build-time metadata injection |
| src/main.rs | 146 | Entry point, output formatting, main loop |
| src/cli.rs | 85 | Command-line argument parsing |
| src/scanner.rs | 170 | Directory scanning, name validation, file deletion |
| .gitignore | 10 | Git ignore patterns |

**Total Source Lines**: ~475 (excluding generated/lock files)

## Review Categories

### 1. Correctness
- [ ] Reserved name detection covers all Windows reserved names
- [ ] Extension handling (e.g., nul.txt) works correctly
- [ ] Path canonicalization handles edge cases
- [ ] \\?\ prefix applied correctly for Windows API calls
- [ ] Directory vs file deletion handled properly

### 2. Security
- [ ] No path traversal vulnerabilities
- [ ] Safe handling of symbolic links
- [ ] No command injection risks
- [ ] Proper error handling for permission issues

### 3. Error Handling
- [ ] All I/O operations have proper error handling
- [ ] Errors are reported clearly to users
- [ ] Graceful degradation on partial failures
- [ ] Non-fatal warnings vs fatal errors distinction

### 4. Code Quality
- [ ] Consistent style and formatting
- [ ] Appropriate use of Rust idioms
- [ ] No unnecessary allocations
- [ ] Clear separation of concerns
- [ ] Adequate documentation

### 5. Dependencies
- [ ] Dependencies are necessary and appropriate
- [ ] No known vulnerabilities
- [ ] Platform-specific deps correctly scoped

### 6. Testing
- [ ] Unit tests cover core logic
- [ ] Edge cases tested
- [ ] Test coverage gaps identified

### 7. Usability
- [ ] CLI interface is intuitive
- [ ] Help text is clear and complete
- [ ] Output is readable and informative
- [ ] Dry-run mode works correctly

## Review Order

1. **Cargo.toml** - Understand dependencies and build setup
2. **build.rs** - Review build-time code
3. **src/cli.rs** - Review CLI definition
4. **src/scanner.rs** - Core logic (most critical)
5. **src/main.rs** - Integration and output

## Key Risk Areas

1. **scanner.rs:is_reserved_name()** - Must correctly identify all reserved names
2. **scanner.rs:delete_invalid_file()** - Windows API usage with unsafe code
3. **scanner.rs:scan_directory_inner()** - Recursion and error handling
4. **main.rs:main()** - Proper handling of dry-run vs actual deletion
