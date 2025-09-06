# Dependency Cleaner

> 💡 **Acknowledgment**: This tool was developed using the Qwen2.5-Coder large language model and Qoder IDE intelligent programming tools. If this tool helps you, please share it with more developers who might need it!

A cross-platform, high-performance, extensible local dependency cache scanning and cleaning tool.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)
![Platform](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg)

## 🎯 Project Goals

Develop a graphical desktop application for quickly scanning dependency cache directories (such as node_modules) in all web projects (or other project types) under a specified directory, listing their paths, sizes, file counts, and other information, with support for user selection and batch deletion.

## ✨ Key Features

- 🔍 **Smart Scanning**: High-performance concurrent scanning supporting multiple cache directory types
- 🗂️ **Multi-type Support**: node_modules, CMake build, Rust target, etc.
- 📊 **Detailed Statistics**: Display directory size, file count, and other detailed information
- 🛡️ **Safe Deletion**: Intelligent path checking to prevent accidental deletion of important files
- 🚀 **High Performance**: Rayon-based parallel processing supporting large-scale scanning
- 🖥️ **Cross-platform**: Native support for macOS, Windows, Linux
- 📋 **User-friendly**: Clean and intuitive graphical interface
- 🌍 **Multi-language Support**: Support for 12 international languages with automatic system language detection

## 🛠️ Tech Stack

- **GUI Framework**: egui + eframe
- **Concurrency Model**: rayon (CPU-intensive) + tokio (async tasks)
- **File System**: walkdir + fs_extra
- **Logging System**: tracing + tracing-subscriber
- **Build Tool**: cargo
- **Testing Framework**: cargo test + tempfile + assert_fs

## 📋 Supported Languages

| Language | Code | Status |
|----------|------|--------|
| English | en | ✅ Supported |
| Chinese | zh | ✅ Supported |
| French | fr | ✅ Supported |
| Japanese | ja | ✅ Supported |
| German | de | ✅ Supported |
| Spanish | es | ✅ Supported |
| Italian | it | ✅ Supported |
| Russian | ru | ✅ Supported |
| Korean | ko | ✅ Supported |
| Portuguese | pt | ✅ Supported |
| Arabic | ar | ✅ Supported |
| Dutch | nl | ✅ Supported |

## 📦 Supported Cache Types

| Type | Directory Name | Detection Method | Status |
|------|----------------|------------------|--------|
| Node.js | `node_modules` | Directory name matching | ✅ Supported |
| CMake | `build` | Exists CMakeCache.txt or CMakeLists.txt | ✅ Supported |
| Rust | `target` | Parent directory contains Cargo.toml | ✅ Supported |

## 🚀 Quick Start

### Requirements

- Rust 1.70+
- System dependencies (Linux requires additional GUI libraries)

### Build and Run

```bash
# Clone the project
git clone <repository-url>
cd dependencyClear

# Build and run
cargo run

# Release build
cargo build --release
```

### Run Tests

```bash
# Run all tests
cargo test

# Run specific tests
cargo test test_directory_scanner

# Show test output
cargo test -- --nocapture
```

## 📖 Usage Guide

### Basic Operations

1. **Select Root Directory**: Click the "Select Root Directory" button to choose the folder to scan
2. **Configure Scan Types**: Check the cache types to scan (node_modules, build, target)
3. **Start Scanning**: Click the "Scan" button and wait for completion
4. **View Results**: Check the found cache directories in the results table
5. **Select for Deletion**: Check the directories to delete and click "Delete Selected"
6. **Confirm Deletion**: Confirm the deletion operation in the confirmation dialog

### Advanced Features

- **Detailed Logging**: Enable "Verbose Logging" to view detailed scanning and deletion processes
- **Progress Monitoring**: Real-time view of scanning progress and status
- **Batch Operations**: Support for select all/clear selection and other batch operations
- **Safety Protection**: Automatic detection of dangerous paths to prevent deletion of system files
- **Multi-language Support**: The application automatically detects system language and displays the corresponding interface language
- **Debug Mode**: In debug builds, you can manually switch languages using the language selector in the title bar

## 🏗️ Project Structure

```
src/
├── main.rs                 # Application entry
├── app.rs                  # Main application logic
├── types.rs                # Core data types
├── scanner/                # Scanner module
│   ├── mod.rs
│   ├── scanner.rs          # Core scanning logic
│   ├── types.rs            # Cache type definitions
│   └── utils.rs            # Utility functions
├── ui/                     # User interface
│   ├── mod.rs
│   └── views.rs            # Interface components
├── i18n/                   # Internationalization module
│   ├── mod.rs              # Language manager
│   └── locales.rs          # Translation files
├── task/                   # Background task management
│   └── background.rs       # Task manager
└── logging/                # Logging system
    └── mod.rs
```

## 🧪 Test Coverage

The project includes comprehensive test coverage:

- **Unit Tests**: 34+ test cases covering all core functionality
- **Integration Tests**: End-to-end functionality testing
- **Performance Tests**: Concurrent scanning performance verification
- **Security Tests**: Path safety check verification

```bash
# View test coverage
cargo test -- --show-output

# Test specific modules
cargo test scanner::
cargo test ui::
cargo test task::
```

## 🔧 Development Guide

### Adding New Cache Types

1. Implement the `CacheDirectoryType` trait in `src/scanner/types.rs`
2. Register the new type in `DirectoryTypeManager::new()`
3. Add corresponding checkboxes in the UI
4. Write corresponding tests

Example:
```rust
#[derive(Debug, Clone)]
pub struct NewCacheType {
    enabled: bool,
}

impl CacheDirectoryType for NewCacheType {
    fn name(&self) -> &str { "new_cache" }
    fn matches(&self, path: &Path) -> bool {
        // Implement matching logic
    }
    // ... other methods
}
```

### Performance Optimization

- Scanning uses `rayon::par_iter()` for parallel processing
- Size calculation uses hierarchical parallel strategy
- UI updates through async message passing to avoid blocking
- Memory usage optimization supporting large-scale directory scanning

## 📊 Performance Metrics

- **Scanning Speed**: >1000 directories/second (hardware dependent)
- **Memory Usage**: ~50MB base memory + scan results
- **Response Time**: UI maintains <16ms response time
- **Concurrency**: Automatically adjusts based on CPU core count

## 🛡️ Security Features

- **Path Validation**: Prevents deletion of system critical directories
- **Depth Checking**: Refuses to delete directories with insufficient path depth
- **Name Validation**: Only allows deletion of known cache directory types
- **Confirmation Mechanism**: Requires user confirmation before deletion

## 🐛 Troubleshooting

### Common Issues

1. **Compilation Errors**: Ensure Rust version >= 1.70
2. **GUI Display Issues**: Linux users need to install `libgtk-3-dev`
3. **Permission Issues**: Ensure read permissions for target directories
4. **Performance Issues**: Check available memory and CPU usage

### Debug Mode

```bash
# Enable verbose logging
RUST_LOG=debug cargo run

# Run specific tests
cargo test test_name -- --nocapture
```

## 🤝 Contributing

Contributions are welcome! Please follow these steps:

1. Fork the project
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Create a Pull Request

### Code Standards

- Use `cargo fmt` to format code
- Run `cargo clippy` to check code quality
- Ensure all tests pass with `cargo test`
- Add corresponding tests for new features

## 📜 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🗺️ Roadmap

### v0.1 ✅
- [x] Support node_modules scanning and deletion
- [x] Basic GUI interface
- [x] Concurrent scanning implementation

### v0.2 ✅
- [x] Logging system
- [x] Complete test coverage
- [x] Multi-type cache support
- [x] 12-language internationalization support
- [x] Intelligent language detection (macOS/Windows)

### v0.3 🔄
- [ ] Configuration file support
- [ ] Scan history records
- [ ] More cache type support

### v1.0 📋
- [ ] Installer creation
- [ ] Translation optimization for more languages
- [ ] Plugin system

## 📞 Contact

- Project Homepage: [GitHub Repository]
- Issue Reports: [Issues]
- Feature Suggestions: [Discussions]

---

**Disclaimer**: Please ensure you have backed up important data before using this tool to delete files. The authors are not responsible for data loss.