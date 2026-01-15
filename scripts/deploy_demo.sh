#!/bin/bash

# Oxide Platform Demo Deployment Script
# This script handles deployment of the unified system demo to various platforms

set -e

echo "🚀 Deploying Oxide Platform Unified System Demo"
echo "=============================================="

# Configuration
DEMO_NAME="oxide-demo"
VERSION=$(date +%Y%m%d)
BUILD_DIR="target/demo_package"
DEPLOY_DIR="deploy"

# Parse command line arguments
DEPLOY_TARGET=""
CLEAN_BUILD=false
SKIP_TESTS=false
UPLOAD_REMOTE=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --target)
            DEPLOY_TARGET="$2"
            shift 2
            ;;
        --clean)
            CLEAN_BUILD=true
            shift
            ;;
        --skip-tests)
            SKIP_TESTS=true
            shift
            ;;
        --upload)
            UPLOAD_REMOTE=true
            shift
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --target PLATFORM    Deploy to specific platform (local, github, docker)"
            echo "  --clean            Clean build before deployment"
            echo "  --skip-tests       Skip tests during build"
            echo "  --upload           Upload to remote repository"
            echo "  --help             Show this help message"
            exit 0
            ;;
        *)
            echo "❌ Unknown option: $1"
            exit 1
            ;;
    esac
done

# Function to build the demo
build_demo() {
    echo "🔨 Building demo..."
    
    if [ "$CLEAN_BUILD" = true ]; then
        echo "🧹 Cleaning previous builds..."
        cargo clean
    fi
    
    if [ "$SKIP_TESTS" = false ]; then
        echo "🧪 Running tests..."
        cargo test --lib --bins
    else
        echo "⏭️  Skipping tests..."
    fi
    
    echo "🔨 Building release version..."
    cargo build --release --bin oxide-demo
    
    echo "📦 Creating demo package..."
    ./scripts/build_demo.sh
}

# Function to deploy locally
deploy_local() {
    echo "🏠 Deploying to local directory..."
    
    mkdir -p "$DEPLOY_DIR"
    
    # Copy demo package
    cp -r "$BUILD_DIR"/* "$DEPLOY_DIR/"
    
    # Create deployment metadata
    cat > "$DEPLOY_DIR/deploy.json" << EOF
{
    "name": "$DEMO_NAME",
    "version": "$VERSION",
    "build_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
    "platform": "$(uname -s | tr '[:upper:]' '[:lower:]')",
    "arch": "$(uname -m)",
    "deploy_type": "local"
}
EOF
    
    echo "✅ Local deployment completed: $DEPLOY_DIR"
}

# Function to deploy to GitHub releases
deploy_github() {
    echo "🐙 Preparing GitHub release..."
    
    # Check if gh CLI is available
    if ! command -v gh &> /dev/null; then
        echo "❌ GitHub CLI (gh) is not installed. Please install it first."
        echo "   Visit: https://cli.github.com/"
        return 1
    fi
    
    # Get current git tag or create one
    CURRENT_TAG=$(git describe --tags --abbrev=0 2>/dev/null || echo "")
    if [ -z "$CURRENT_TAG" ]; then
        NEW_TAG="demo-v$VERSION"
        echo "🏷️  Creating new tag: $NEW_TAG"
        git tag -a "$NEW_TAG" -m "Demo release $VERSION"
        git push origin --tags
        CURRENT_TAG="$NEW_TAG"
    fi
    
    # Create GitHub release
    echo "🚀 Creating GitHub release..."
    gh release create "$CURRENT_TAG" \
        "$BUILD_DIR"/*.tar.gz \
        --title "Oxide Demo $VERSION" \
        --notes "Oxide Platform Unified System Demo Release

Features:
- GPU-accelerated AI/ML operations
- Real-time graphics with neural enhancement  
- ML-powered fact-checking
- Cross-platform performance optimization
- Interactive command-line interface

See docs/UNIFIED_SYSTEM_DEMO.md for usage instructions."
    
    echo "✅ GitHub release created: $CURRENT_TAG"
}

# Function to deploy using Docker
deploy_docker() {
    echo "🐳 Preparing Docker deployment..."
    
    # Create Dockerfile
    cat > Dockerfile << 'EOF'
FROM rust:1.70 as builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY scripts ./scripts
COPY docs ./docs

RUN cargo build --release --bin oxide-demo

FROM ubuntu:22.04

# Install dependencies
RUN apt-get update && apt-get install -y \
    libgl1-mesa-glx \
    libegl1-mesa \
    libxrandr2 \
    libasound2 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/oxide-demo /usr/local/bin/
COPY docs/UNIFIED_SYSTEM_DEMO.md /usr/local/share/doc/

# Create non-root user
RUN useradd -m -u 1000 demo
USER demo

ENTRYPOINT ["/usr/local/bin/oxide-demo"]
CMD ["--help"]
EOF
    
    # Build Docker image
    echo "🔨 Building Docker image..."
    docker build -t "oxide-demo:$VERSION" .
    docker build -t "oxide-demo:latest" .
    
    # Test the image
    echo "🧪 Testing Docker image..."
    docker run --rm "oxide-demo:$VERSION" --help
    
    echo "✅ Docker image built successfully"
    echo "   To run: docker run --rm oxide-demo"
    echo "   To run interactively: docker run -it --rm oxide-demo"
}

# Function to create package for distribution
create_distribution() {
    echo "📦 Creating distribution package..."
    
    DIST_DIR="dist"
    mkdir -p "$DIST_DIR"
    
    # Copy all necessary files
    cp -r "$BUILD_DIR" "$DIST_DIR/$DEMO_NAME-$VERSION"
    
    # Create installation script
    cat > "$DIST_DIR/install.sh" << 'EOF'
#!/bin/bash

# Oxide Demo Installation Script

set -e

DEMO_NAME="oxide-demo"
INSTALL_DIR="$HOME/.local/bin"
BIN_DIR="$INSTALL_DIR/bin"

echo "🚀 Installing Oxide Platform Demo"

# Create installation directory
mkdir -p "$BIN_DIR"

# Copy executable
cp oxide-demo-release "$BIN_DIR/$DEMO_NAME"
chmod +x "$BIN_DIR/$DEMO_NAME"

# Add to PATH if not already present
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
    echo "⚠️  Please add $BIN_DIR to your PATH:"
    echo "   export PATH=\"\$PATH:$BIN_DIR\""
    echo "   Or add this line to your ~/.bashrc or ~/.zshrc"
fi

echo "✅ Installation completed!"
echo "   Run: $DEMO_NAME --help"
EOF

chmod +x "$DIST_DIR/install.sh"
    
    # Create distribution archive
    cd "$DIST_DIR"
    tar -czf "${DEMO_NAME}-${VERSION}-$(uname -s | tr '[:upper:]' '[:lower:]').tar.gz" "$DEMO_NAME-$VERSION"
    zip -r "${DEMO_NAME}-${VERSION}-$(uname -s | tr '[:upper:]' '[:lower:]').zip" "$DEMO_NAME-$VERSION" > /dev/null
    cd ..
    
    echo "✅ Distribution package created: $DIST_DIR/"
}

# Function to upload to remote (if configured)
upload_remote() {
    echo "☁️  Uploading to remote storage..."
    
    # This would be customized based on your deployment target
    # For example, AWS S3, Google Cloud Storage, etc.
    
    if [ -f ".deploy-config" ]; then
        source .deploy-config
        
        case "$REMOTE_TYPE" in
            "s3")
                if command -v aws &> /dev/null; then
                    aws s3 sync "$BUILD_DIR" "s3://$REMOTE_BUCKET/oxide-demo/$VERSION/" --acl public-read
                    echo "✅ Uploaded to S3: s3://$REMOTE_BUCKET/oxide-demo/$VERSION/"
                else
                    echo "⚠️  AWS CLI not found. Skipping S3 upload."
                fi
                ;;
            "gcs")
                if command -v gsutil &> /dev/null; then
                    gsutil -m cp -r "$BUILD_DIR" "gs://$REMOTE_BUCKET/oxide-demo/$VERSION/"
                    echo "✅ Uploaded to GCS: gs://$REMOTE_BUCKET/oxide-demo/$VERSION/"
                else
                    echo "⚠️  gsutil not found. Skipping GCS upload."
                fi
                ;;
            *)
                echo "⚠️  Unknown remote type: $REMOTE_TYPE"
                ;;
        esac
    else
        echo "⚠️  No remote configuration found (.deploy-config)"
    fi
}

# Function to run health check
health_check() {
    echo "🔍 Running health check..."
    
    # Test the built demo
    if [ -f "target/release/oxide-demo" ]; then
        echo "🧪 Testing demo executable..."
        timeout 10s target/release/oxide-demo --help > /dev/null 2>&1
        if [ $? -eq 0 ]; then
            echo "✅ Demo executable works correctly"
        else
            echo "❌ Demo executable failed health check"
            return 1
        fi
    else
        echo "❌ Demo executable not found"
        return 1
    fi
    
    # Check file sizes
    DEBUG_SIZE=$(stat -f%z "target/debug/oxide-demo" 2>/dev/null || echo "0")
    RELEASE_SIZE=$(stat -f%z "target/release/oxide-demo" 2>/dev/null || echo "0")
    
    echo "📊 File sizes:"
    echo "   Debug: $(numfmt --to=iec-i --suffix=B $DEBUG_SIZE 2>/dev/null || echo "$DEBUG_SIZE bytes")"
    echo "   Release: $(numfmt --to=iec-i --suffix=B $RELEASE_SIZE 2>/dev/null || echo "$RELEASE_SIZE bytes")"
    
    # Performance check
    echo "⚡ Performance check..."
    START_TIME=$(date +%s)
    timeout 5s target/release/oxide-demo --auto > /dev/null 2>&1 || true
    END_TIME=$(date +%s)
    DURATION=$((END_TIME - START_TIME))
    
    if [ $DURATION -lt 30 ]; then
        echo "✅ Performance check passed (${DURATION}s)"
    else
        echo "⚠️  Performance check took ${DURATION}s (expected <30s)"
    fi
}

# Main deployment workflow
main() {
    echo "🎯 Deployment target: ${DEPLOY_TARGET:-local}"
    
    # Build the demo
    build_demo
    
    # Run health check
    if health_check; then
        echo "✅ Health check passed"
    else
        echo "❌ Health check failed"
        exit 1
    fi
    
    # Deploy based on target
    case "$DEPLOY_TARGET" in
        "local")
            deploy_local
            ;;
        "github")
            deploy_github
            ;;
        "docker")
            deploy_docker
            ;;
        "dist")
            create_distribution
            ;;
        "all")
            deploy_local
            create_distribution
            deploy_docker
            ;;
        *)
            echo "❌ Unknown deployment target: $DEPLOY_TARGET"
            echo "Available targets: local, github, docker, dist, all"
            exit 1
            ;;
    esac
    
    # Upload to remote if requested
    if [ "$UPLOAD_REMOTE" = true ]; then
        upload_remote
    fi
    
    echo ""
    echo "🎉 Deployment completed successfully!"
    echo "📦 Deployment summary:"
    
    case "$DEPLOY_TARGET" in
        "local"|"all")
            echo "   Local deployment: $DEPLOY_DIR"
            ;;
        "github"|"all")
            echo "   GitHub release: Created"
            ;;
        "docker"|"all")
            echo "   Docker image: oxide-demo:$VERSION, oxide-demo:latest"
            ;;
        "dist"|"all")
            echo "   Distribution: dist/"
            ;;
    esac
    
    echo ""
    echo "🚀 To test the deployment:"
    echo "   Local: cd $DEPLOY_DIR && ./run_demo.sh"
    echo "   Docker: docker run --rm oxide-demo"
    echo "   Cargo: cargo run --bin oxide-demo"
}

# Run main function
main "$@"
