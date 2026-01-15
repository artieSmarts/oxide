#!/bin/bash

# Oxide Platform Demo Build Script
# This script builds the unified system demo with all dependencies

set -e

echo "🚀 Building Oxide Platform Unified System Demo"
echo "=============================================="

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "❌ Error: Cargo.toml not found. Please run from the oxide project root."
    exit 1
fi

# Display system information
echo "🔍 System Information:"
echo "  Operating System: $(uname -s)"
echo "  Architecture: $(uname -m)"
echo "  Rust Version: $(rustc --version)"
echo "  Cargo Version: $(cargo --version)"
echo ""

# Check Rust version
RUST_VERSION=$(rustc --version | cut -d' ' -f2)
REQUIRED_VERSION="1.70.0"

if ! cargo version --quiet || [ "$(printf '%s\n' "$REQUIRED_VERSION" "$RUST_VERSION" | sort -V | head -n1)" = "$REQUIRED_VERSION" ]; then
    echo "⚠️  Warning: Rust version $RUST_VERSION detected. Version $REQUIRED_VERSION or higher is recommended."
fi

# Update dependencies
echo "📦 Updating dependencies..."
cargo fetch

# Clean previous builds
echo "🧹 Cleaning previous builds..."
cargo clean

# Run tests first to ensure everything works
echo "🧪 Running tests..."
cargo test --lib --bins

# Build debug version
echo "🔨 Building debug version..."
cargo build --bin oxide-demo

# Build release version
echo "🔨 Building release version..."
cargo build --release --bin oxide-demo

# Create demo package
echo "📦 Creating demo package..."
mkdir -p target/demo_package

# Copy executables
cp target/debug/oxide-demo target/demo_package/oxide-demo-debug
cp target/release/oxide-demo target/demo_package/oxide-demo-release

# Copy documentation
if [ -f "docs/UNIFIED_SYSTEM_DEMO.md" ]; then
    cp docs/UNIFIED_SYSTEM_DEMO.md target/demo_package/
fi

# Copy configuration files
mkdir -p target/demo_package/config

# Create demo launcher script
cat > target/demo_package/run_demo.sh << 'EOF'
#!/bin/bash

# Oxide Platform Demo Launcher

echo "🎯 Starting Oxide Platform Unified System Demo"
echo "=============================================="

# Detect operating system
OS=$(uname -s)

case "$OS" in
    Darwin*)
        echo "✅ Detected macOS - Full Metal support available"
        EXECUTABLE="./oxide-demo-release"
        ;;
    Linux*)
        echo "⚠️  Detected Linux - Limited Metal support"
        EXECUTABLE="./oxide-demo-debug"
        ;;
    MINGW*|CYGWIN*)
        echo "⚠️  Detected Windows - Limited Metal support"
        EXECUTABLE="./oxide-demo-debug"
        ;;
    *)
        echo "⚠️  Unknown operating system - Using debug build"
        EXECUTABLE="./oxide-demo-debug"
        ;;
esac

# Check if executable exists
if [ ! -f "$EXECUTABLE" ]; then
    echo "❌ Demo executable not found: $EXECUTABLE"
    echo "Please run the build script first."
    exit 1
fi

# Make executable
chmod +x "$EXECUTABLE"

# Run the demo
echo "🚀 Launching demo..."
"$EXECUTABLE" "$@"
EOF

chmod +x target/demo_package/run_demo.sh

# Create README for demo package
cat > target/demo_package/README.md << 'EOF'
# Oxide Platform Unified System Demo

This package contains the pre-built Oxide Platform demonstration binary.

## Quick Start

### macOS (Recommended)
```bash
./run_demo.sh
```

### Linux/Windows
```bash
./oxide-demo-debug
```

## Options

- Interactive mode (default): `./run_demo.sh`
- Automated mode: `./run_demo.sh --auto`
- Help: `./run_demo.sh --help`

## System Requirements

- **macOS**: Full Metal support, 4GB+ RAM
- **Linux/Windows**: Limited features, 4GB+ RAM
- **CPU**: Intel i5/Apple M1 or equivalent
- **GPU**: Modern GPU with compute capabilities

## Features Demonstrated

- GPU-accelerated AI/ML operations
- Real-time graphics with neural enhancement
- ML-powered fact-checking
- Cross-platform performance optimization
- Unified system architecture

## Troubleshooting

If you encounter issues:
1. Ensure system compatibility
2. Check available memory
3. Update GPU drivers (macOS)
4. Review documentation in UNIFIED_SYSTEM_DEMO.md

For more information, see the complete documentation.
EOF

# Create checksums
echo "🔐 Creating checksums..."
cd target/demo_package
sha256sum oxide-demo-debug > oxide-demo-debug.sha256
sha256sum oxide-demo-release > oxide-demo-release.sha256
sha256sum run_demo.sh > run_demo.sh.sha256

# Create release archive
echo "📦 Creating release archive..."
tar -czf oxide-demo-$(date +%Y%m%d)-$(uname -s | tr '[:upper:]' '[:lower:]').tar.gz .

# Display build summary
echo ""
echo "✅ Build completed successfully!"
echo "================================="
echo "📁 Build outputs:"
echo "   Debug binary: target/debug/oxide-demo"
echo "   Release binary: target/release/oxide-demo"
echo "   Demo package: target/demo_package/"
echo "   Release archive: target/demo_package/oxide-demo-$(date +%Y%m%d)-$(uname -s | tr '[:upper:]' '[:lower:]').tar.gz"
echo ""
echo "🚀 To run the demo:"
echo "   Interactive: cargo run --bin oxide-demo"
echo "   Automated: cargo run --bin oxide-demo -- --auto"
echo "   From package: cd target/demo_package && ./run_demo.sh"
echo ""
echo "📖 For more information, see docs/UNIFIED_SYSTEM_DEMO.md"
