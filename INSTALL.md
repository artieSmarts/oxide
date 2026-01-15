# Oxide Installation Guide

This guide provides step-by-step installation instructions for Oxide on all supported platforms. Choose your operating system below for detailed instructions.

## Quick Installation

| Platform | Recommended Method | Download Size | Time |
|----------|-------------------|---------------|------|
| **macOS** | .dmg installer | ~85MB | 2-3 minutes |
| **Windows** | .exe installer | ~90MB | 3-5 minutes |
| **Linux** | AppImage or package manager | ~95MB | 2-4 minutes |

---

## 🖥️ macOS Installation

### Prerequisites
- macOS 10.15 (Catalina) or later
- Administrator privileges
- At least 1GB free disk space

### Method 1: Download Installer (Recommended)

1. **Download the latest release**
   - Visit our [Releases page](https://github.com/oxide/browser/releases)
   - Download `Oxide-macOS.dmg` (approximately 85MB)

2. **Install Oxide**
   ```bash
   # Mount the DMG file
   open Oxide-macOS.dmg
   
   # Drag Oxide to Applications folder
   # This creates a symbolic link in /Applications
   ```

3. **Launch Oxide**
   - Open Applications folder
   - Double-click "Oxide" to launch
   - If you see a security warning, go to System Preferences → Security & Privacy → General and click "Open Anyway"

### Method 2: Homebrew (Future Support)
```bash
# Will be available soon
brew install oxide-browser
```

### Troubleshooting macOS Installation

#### "Oxide is damaged and can't be opened"
```bash
# Remove quarantine attribute
sudo xattr -rd com.apple.quarantine /Applications/Oxide.app
```

#### Permission errors
```bash
# Fix permissions
sudo chown -R $(whoami) ~/Library/Application\ Support/Oxide
```

#### Old version cleanup
```bash
# Remove previous installations
rm -rf ~/Library/Application\ Support/Oxide
rm -rf ~/Library/Caches/com.oxide.browser
```

---

## 🪟 Windows Installation

### Prerequisites
- Windows 10 (version 1903) or later
- Administrator privileges
- Microsoft Visual C++ Redistributable 2019+ (usually pre-installed)
- At least 1GB free disk space

### Method 1: Download Installer (Recommended)

1. **Download the latest release**
   - Visit our [Releases page](https://github.com/oxide/browser/releases)
   - Download `Oxide-Setup.exe` (approximately 90MB)

2. **Run the installer**
   - Double-click `Oxide-Setup.exe`
   - If Windows shows a SmartScreen warning, click "More info" then "Run anyway"
   - Follow the installation wizard

3. **Installation options**
   ```
   ✓ Desktop shortcut
   ✓ Start menu entry
   ✓ File associations (optional)
   ✓ Add to PATH (optional)
   ```

4. **Launch Oxide**
   - Use desktop shortcut or start menu
   - Or run from command line: `oxide`

### Method 2: Portable Version

1. **Download portable edition**
   - Download `Oxide-Portable.zip`
   - Extract to desired location (e.g., `C:\Oxide\`)

2. **Run directly**
   ```cmd
   cd C:\Oxide
   oxide.exe
   ```

### Troubleshooting Windows Installation

#### Installer won't run
```cmd
# Run as administrator
# Right-click oxide-setup.exe → "Run as administrator"

# Or use PowerShell
Start-Process "oxide-setup.exe" -Verb RunAs
```

#### Missing Visual C++ Redistributable
- Download from [Microsoft](https://docs.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
- Install both x64 and x86 versions if unsure

#### Antivirus interference
- Add oxide.exe to antivirus exclusions
- Temporary disable real-time protection during installation

#### Installation fails
```cmd
# Check Windows version compatibility
winver

# Clear Windows installer cache
cleanmgr /sagerun:1

# Run installer in compatibility mode
# Right-click installer → Properties → Compatibility → Windows 8
```

---

## 🐧 Linux Installation

### Prerequisites
- Linux kernel 5.4 or later
- glibc 2.28 or later
- X11 or Wayland display server
- At least 1GB free disk space

### Method 1: AppImage (Universal)

1. **Download AppImage**
   ```bash
   # Download latest release
   wget https://github.com/oxide/browser/releases/latest/download/Oxide-Linux.AppImage
   chmod +x Oxide-Linux.AppImage
   ```

2. **Run Oxide**
   ```bash
   ./Oxide-Linux.AppImage
   ```

3. **Optional: Create desktop shortcut**
   ```bash
   # Move to applications directory
   mkdir -p ~/.local/bin
   mv Oxide-Linux.AppImage ~/.local/bin/oxide
   
   # Create desktop entry
   cat > ~/.local/share/applications/oxide.desktop << EOF
   [Desktop Entry]
   Name=Oxide
   Comment=AI-Powered Web Browser
   Exec=~/.local/bin/oxide
   Icon=oxide
   Terminal=false
   Type=Application
   Categories=Network;WebBrowser;
   EOF
   ```

### Method 2: Package Manager (Ubuntu/Debian)

```bash
# Add repository (coming soon)
curl -fsSL https://repository.oxide.dev/keys/gpg | sudo gpg --dearmor -o /usr/share/keyrings/oxide-archive-keyring.gpg
echo "deb [signed-by=/usr/share/keyrings/oxide-archive-keyring.gpg] https://repository.oxide.dev/apt stable main" | sudo tee /etc/apt/sources.list.d/oxide.list

# Install
sudo apt update
sudo apt install oxide-browser
```

### Method 3: Package Manager (Fedora/RHEL)

```bash
# Add repository (coming soon)
sudo dnf config-manager --add-repo https://repository.oxide.dev/fedora/oxide.repo

# Install
sudo dnf install oxide-browser
```

### Method 4: Package Manager (Arch Linux)

```bash
# Add to AUR (coming soon)
yay -S oxide-browser

# Or manually
git clone https://aur.archlinux.org/oxide-browser.git
cd oxide-browser
makepkg -si
```

### Method 5: Snap (Universal)

```bash
# Install via Snap
sudo snap install oxide-browser

# Or from edge channel for latest features
sudo snap install oxide-browser --edge
```

### Method 6: Flatpak (Universal)

```bash
# Add Flathub repository
flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo

# Install
flatpak install flathub dev.oxide.browser
```

### Troubleshooting Linux Installation

#### AppImage won't run
```bash
# Check if FUSE is installed
sudo apt install fuse  # Ubuntu/Debian
sudo dnf install fuse  # Fedora/RHEL

# Make executable
chmod +x Oxide-Linux.AppImage

# Run with explicit path
./Oxide-Linux.AppImage --no-sandbox
```

#### Missing dependencies
```bash
# Ubuntu/Debian
sudo apt update
sudo apt install libgtk-3-0 libnss3 libasound2

# Fedora/RHEL
sudo dnf install gtk3 nss alsa-lib

# Arch Linux
sudo pacman -S gtk3 nss alsa-lib
```

#### Display server issues
```bash
# For Wayland issues
oxide --enable-features=UseSkiaRenderer

# For X11 issues
oxide --enable-features=VaapiVideoDecoder
```

#### Permission issues
```bash
# Fix permissions
sudo chown -R $USER:$USER ~/.config/oxide
chmod +x Oxide-Linux.AppImage
```

---

## 📱 Mobile Installation

### Android (Future Support)
- Google Play Store (planned)
- Direct APK download (planned)
- F-Droid (planned)

### iOS (Future Support)
- App Store (planned)

---

## 🔧 Advanced Installation

### Development Installation

For developers who want to build from source:

```bash
# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone repository
git clone https://github.com/oxide/browser.git
cd browser

# Build Oxide
cargo build --release

# Run
./target/release/oxide
```

### Custom Installation Paths

#### macOS
```bash
# Custom installation directory
open Oxide-macOS.dmg
# Drag to desired location instead of /Applications
```

#### Windows
```cmd
# Custom installation path
oxide-setup.exe /S /D=C:\Custom\Path\Oxide
```

#### Linux
```bash
# Custom AppImage location
mv Oxide-Linux.AppImage ~/bin/oxide
export PATH="$HOME/bin:$PATH"
```

### Network Installation

#### Silent Installation (Windows)
```cmd
oxide-setup.exe /S /D=C:\Program Files\Oxide
```

#### Unattended Installation (Linux)
```bash
# Download and run without user interaction
wget -qO- https://github.com/oxide/browser/releases/latest/download/Oxide-Linux.AppImage | bash
```

---

## 🔄 Updating Oxide

### Automatic Updates
Oxide includes an automatic update mechanism that checks for new versions on startup.

### Manual Updates

#### macOS
```bash
# Download new version and replace
open Oxide-macOS.dmg
# Drag new version to Applications folder (overwrites old version)
```

#### Windows
```cmd
# Run new installer (automatically uninstalls old version)
oxide-setup-new.exe
```

#### Linux
```bash
# Download new AppImage
wget https://github.com/oxide/browser/releases/latest/download/Oxide-Linux.AppImage
chmod +x Oxide-Linux.AppImage

# Replace old version
mv Oxide-Linux.AppImage ~/.local/bin/oxide
```

---

## 🛠️ Installation Verification

After installation, verify that Oxide is working correctly:

1. **Launch Oxide**
2. **Check version**
   - Help → About (or press F1)
   - Should display version number and build information

3. **Test basic functionality**
   - Navigate to https://example.com
   - Check if pages load correctly
   - Test AI assistant (if enabled)

4. **Verify settings**
   - Check privacy settings
   - Confirm data directory location
   - Test sync functionality (if enabled)

---

## 📞 Installation Support

### Getting Help

If you encounter issues during installation:

1. **Check [Troubleshooting Guide](./TROUBLESHOOTING.md)**
2. **Search existing [GitHub Issues](https://github.com/oxide/browser/issues)**
3. **Create a new issue** with installation details:
   - Operating system and version
   - Installation method used
   - Error messages (if any)
   - Screenshots (if helpful)

### Reporting Installation Problems

When reporting installation issues, please include:

```
Platform: [macOS/Windows/Linux] [version]
Installation Method: [dmg/exe/AppImage/package manager]
Error Message: [exact text]
Steps Taken: [what you did before the error]
System Specs: [RAM, processor, available disk space]
```

### Contact Information

- **GitHub Issues**: [Create Issue](https://github.com/oxide/browser/issues/new)
- **Email**: support@oxide.dev
- **Documentation**: [Full Documentation](./docs/)

---

## 🎯 Next Steps

After successful installation:

1. **Read the [User Guide](./USER_GUIDE.md)** to learn about Oxide's features
2. **Configure your [privacy settings](./SECURITY_PRIVACY.md)** for your comfort level
3. **Explore [AI features](./FEATURES.md)** to get the most out of Oxide
4. **Join the community** on [GitHub Discussions](https://github.com/oxide/browser/discussions)

---

*Happy browsing with Oxide! 🚀*