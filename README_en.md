# Deskfile

A command-line tool for generating Linux .desktop files, fully compliant with freedesktop.org specifications.

**中文版本**: [README.md](README.md)

## Features

- 🚀 **Quick Generation** of .desktop files with all required fields and common optional fields
- ✅ **Format Validation** ensures generated files comply with freedesktop.org Desktop Entry Specification v1.5
- 🎯 **User-Friendly** clear command-line interface and detailed error messages
- 🔧 **Flexible Configuration** supports custom fields and advanced options
- 📦 **System Integration** supports direct installation to system application directories

## Installation

### Install via Cargo
```bash
cargo install deskfile
```

### Build from Source
```bash
git clone https://github.com/Liangdi/deskfile
cd deskfile
cargo build --release
```

## Quick Start

### Basic Usage
```bash
# Create basic .desktop file
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "/usr/share/icons/myapp.png"

# Create .desktop file with categories and keywords
deskfile create -n "Text Editor" -e "/usr/bin/textedit" -i "text-editor" \
  --categories "Office,TextEditor" --keywords "text,editor,writing"

# Create terminal application .desktop file
deskfile create -n "Terminal App" -e "/usr/bin/termapp" -i "terminal" \
  --terminal true --comment "A terminal-based application"

# Specify output path and validate
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "myapp" \
  -o "~/Desktop/myapp.desktop" --validate

# Install to system application directory
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "myapp" --install

# Force install to system application directory (overwrite existing file)
deskfile create -n "MyApp" -e "/usr/bin/myapp" -i "myapp" --install --force
```

## Command Arguments

### Required Arguments
- `--name, -n <NAME>`: Application name
- `--exec, -e <EXEC>`: Executable file path
- `--icon, -i <ICON>`: Icon file path

### Optional Arguments
- `--type, -t <TYPE>`: Application type (default: Application)
- `--comment, -c <COMMENT>`: Application description
- `--categories <CATEGORIES>`: Application categories, comma-separated
- `--keywords <KEYWORDS>`: Search keywords, comma-separated
- `--terminal, -T`: Whether to run in terminal (default: false)
- `--startup-notify`: Whether to show startup notification (default: true)
- `--output, -o <OUTPUT>`: Output file path (default: ./<name>.desktop)
- `--install`: Install to system application directory
- `--force`: Force overwrite existing file (used with --install)
- `--validate`: Validate file after generation

## System Installation

The tool automatically detects and selects the most appropriate system application directory:

1. **User Directory** (preferred, no special permissions required):
   - `~/.local/share/applications/`

2. **System Directory** (requires root permissions):
   - `/usr/share/applications/`
   - `/usr/local/share/applications/`

After installation, automatically calls `update-desktop-database` to update the system desktop database.

## Technical Features

- **Programming Language**: Rust (2024 edition)
- **Error Handling**: anyhow + thiserror
- **Logging System**: tracing + tracing-subscriber
- **Command-line Parsing**: clap
- **Performance**: File generation time < 100ms, memory usage < 10MB

## Compatibility

- **Specification Compliance**: freedesktop.org Desktop Entry Specification v1.5
- **Distribution Support**: Ubuntu, Fedora, Arch, openSUSE and other major Linux distributions
- **Desktop Environments**: GNOME, KDE, XFCE, LXDE, etc.
- **Encoding Support**: UTF-8

## Development

```bash
# Run tests
cargo test

# Static check
cargo check

# Build project
cargo build --release
```

## License

MIT License - see [LICENSE](LICENSE) file for details

## Contributing

Issues and Pull Requests are welcome! Please check our [Contributing Guide](CONTRIBUTING.md).

## Support

- **Bug Reports**: [GitHub Issues](https://github.com/Liangdi/deskfile/issues)
- **Feature Requests**: [GitHub Discussions](https://github.com/Liangdi/deskfile/discussions)