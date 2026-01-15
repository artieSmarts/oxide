# Installing OXIDE Browser on Linux

This comprehensive guide covers installing OXIDE Browser on various Linux distributions.

## System Requirements

### Minimum Requirements
- **Operating System**: Linux kernel 4.15+ (Ubuntu 18.04+, Debian 10+, Fedora 30+, etc.)
- **Processor**: x86_64 (Intel/AMD) or ARM64 (Raspberry Pi 4+, Apple Silicon via Rosetta)
- **Memory**: 4GB RAM (8GB recommended)
- **Storage**: 500MB available disk space
- **Graphics**: OpenGL 3.3+ or Vulkan 1.1+ compatible graphics driver
- **Network**: Internet connection for initial setup and updates

### Recommended Requirements (for full AI features)
- **Operating System**: Modern distribution with latest kernel
- **Processor**: Multi-core CPU (Intel Core i5 / AMD Ryzen 5 or equivalent)
- **Memory**: 16GB RAM or more
- **Storage**: 2GB available disk space
- **Graphics**: Dedicated GPU with Vulkan support (NVIDIA/AMD) or modern integrated graphics
- **Network**: High-speed internet connection

### Distribution Support

| Distribution | Status | Version | Notes |
|-------------|--------|---------|--------|
| **Ubuntu** | ✅ Full Support | 18.04+ | Primary development platform |
| **Debian** | ✅ Full Support | 10+ | Stable and testing branches |
| **Fedora** | ✅ Full Support | 30+ | Latest features and updates |
| **Arch Linux** | ✅ Full Support | Rolling | AUR package available |
| **openSUSE** | ✅ Full Support | Leap 15.1+ | Tumbleweed supported |
| **CentOS/RHEL** | ✅ Supported | 8+ | Enterprise environments |
| **Linux Mint** | ✅ Full Support | 19+ | Ubuntu-based support |
| **Elementary OS** | ✅ Full Support | 5.0+ | Ubuntu-based support |

## Installation Methods

### Method 1: Package Managers (Recommended)

#### Ubuntu/Debian (APT)
```bash
# Add OXIDE Browser repository
curl -fsSL https://packages.oxide.dev/gpg | sudo gpg --dearmor -o /usr/share/keyrings/oxide-browser.gpg
echo "deb [signed-by=/usr/share/keyrings/oxide-browser.gpg] https://packages.oxide.dev/apt stable main" | sudo tee /etc/apt/sources.list.d/oxide-browser.list

# Update package list
sudo apt update

# Install OXIDE Browser
sudo apt install oxide-browser

# Or install specific version
sudo apt install oxide-browser=1.0.0
```

#### Fedora (DNF)
```bash
# Add OXIDE Browser repository
sudo dnf config-manager --add-repo https://packages.oxide.dev/fedora/oxide-browser.repo

# Install OXIDE Browser
sudo dnf install oxide-browser

# Or install specific version
sudo dnf install oxide-browser-1.0.0
```

#### Arch Linux (AUR)
```bash
# Using yay (AUR helper)
yay -S oxide-browser

# Using paru (AUR helper)
paru -S oxide-browser

# Manual AUR installation
git clone https://aur.archlinux.org/oxide-browser.git
cd oxide-browser
makepkg -si
```

#### openSUSE (Zypper)
```bash
# Add repository
sudo zypper ar -f https://packages.oxide.dev/opensuse/oxide-browser.repo

# Install OXIDE Browser
sudo zypper install oxide-browser

# Or install specific version
sudo zypper install oxide-browser-1.0.0
```

#### CentOS/RHEL (YUM/DNF)
```bash
# Add OXIDE Browser repository
sudo yum-config-manager --add-repo https://packages.oxide.dev/centos/oxide-browser.repo

# Install OXIDE Browser
sudo yum install oxide-browser

# Or on newer versions with DNF
sudo dnf install oxide-browser
```

### Method 2: Direct Download

1. **Download the Package**
   ```bash
   # Download latest .deb package (Ubuntu/Debian)
   wget https://github.com/oxide/browser/releases/download/v1.0.0/oxide-browser_1.0.0_amd64.deb
   
   # Or download .rpm package (Fedora/CentOS)
   wget https://github.com/oxide/browser/releases/download/v1.0.0/oxide-browser-1.0.0.x86_64.rpm
   
   # Or download .pkg.tar.zst (Arch Linux)
   wget https://github.com/oxide/browser/releases/download/v1.0.0/oxide-browser-1.0.0-x86_64.pkg.tar.zst
   ```

2. **Install the Package**
   ```bash
   # Debian/Ubuntu
   sudo dpkg -i oxide-browser_1.0.0_amd64.deb
   sudo apt-get install -f  # Fix dependencies if needed
   
   # Fedora/CentOS/RHEL
   sudo rpm -ivh oxide-browser-1.0.0.x86_64.rpm
   # Or use DNF
   sudo dnf install oxide-browser-1.0.0.x86_64.rpm
   
   # Arch Linux
   sudo pacman -U oxide-browser-1.0.0-x86_64.pkg.tar.zst
   ```

### Method 3: AppImage (Universal)

For distributions without package support or for testing:

```bash
# Download AppImage
wget https://github.com/oxide/browser/releases/download/v1.0.0/oxide-browser-1.0.0.AppImage

# Make executable
chmod +x oxide-browser-1.0.0.AppImage

# Run OXIDE Browser
./oxide-browser-1.0.0.AppImage
```

**Optional**: Integrate AppImage with system
```bash
# Move to applications directory
sudo mv oxide-browser-1.0.0.AppImage /usr/local/bin/oxide-browser

# Create desktop entry
cat > ~/.local/share/applications/oxide-browser.desktop << EOF
[Desktop Entry]
Name=OXIDE Browser
Comment=AI-Powered Web Browser
Exec=/usr/local/bin/oxide-browser %u
Icon=oxide-browser
Terminal=false
Type=Application
Categories=Network;WebBrowser;
MimeType=text/html;text/xml;application/xhtml+xml;application/xml;x-scheme-handler/http;x-scheme-handler/https;
EOF
```

### Method 4: Snap Package

```bash
# Install from Snap Store
sudo snap install oxide-browser

# Install specific channel
sudo snap install oxide-browser --channel=stable
sudo snap install oxide-browser --channel=beta
sudo snap install oxide-browser --channel=edge
```

### Method 5: Flatpak

```bash
# Add Flathub repository (if not already added)
flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo

# Install OXIDE Browser
flatpak install flathub dev.oxide.Browser

# Run OXIDE Browser
flatpak run dev.oxide.Browser
```

### Method 6: Build from Source

For developers and distributions not yet supported:

1. **Install Rust**
   ```bash
   # Install Rust using rustup
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   
   # Or install via package manager
   # Ubuntu/Debian
   sudo apt install rustc cargo
   
   # Fedora
   sudo dnf install rust cargo
   
   # Arch Linux
   sudo pacman -S rust cargo
   ```

2. **Install System Dependencies**
   ```bash
   # Ubuntu/Debian
   sudo apt install build-essential cmake pkg-config libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
   
   # Fedora
   sudo dnf install gcc gcc-c++ cmake pkg-config gtk3-devel libappindicator-gtk3-devel librsvg2-devel
   
   # Arch Linux
   sudo pacman -S base-devel cmake pkgconfig gtk3 libappindicator-gtk3 librsvg
   ```

3. **Clone and Build**
   ```bash
   git clone https://github.com/oxide/browser.git
   cd browser
   
   # Build release version
   cargo build --release
   
   # Install system-wide (optional)
   sudo cargo install --path .
   
   # Or run directly
   ./target/release/oxide
   ```

## Post-Installation Setup

### Initial Configuration

1. **Privacy Settings**
   - Choose your privacy level (Standard, Enhanced, Maximum)
   - Review and accept the privacy policy
   - Enable local data encryption for enhanced security

2. **Import Data**
   - Import bookmarks from Firefox, Chromium, or other browsers
   - Import browsing history (optional)
   - Import passwords from system keyring or other managers

3. **AI Assistant Setup**
   - Enable AI features for intelligent browsing
   - Configure local vs cloud AI processing preferences
   - Set up voice commands (if supported by your system)

4. **Performance Optimization**
   - Run the hardware detection wizard
   - Choose performance profile based on your system specs
   - Configure graphics backend (X11, Wayland, or auto-detect)

### Linux-Specific Features

#### Desktop Integration
- **Application Menus**: OXIDE appears in application menus under "Internet" or "Network"
- **File Associations**: Handles HTML files and web protocols
- **Desktop Notifications**: Integrates with system notification systems
- **System Tray**: Optional system tray integration for quick access

#### Desktop Environment Support

| Desktop Environment | Status | Notes |
|-------------------|--------|-------|
| **GNOME** | ✅ Full Support | Native GTK integration |
| **KDE Plasma** | ✅ Full Support | Native Qt/KDE integration |
| **XFCE** | ✅ Full Support | Lightweight environment support |
| **LXDE/LXQt** | ✅ Full Support | Minimal resource usage |
| **Cinnamon** | ✅ Full Support | Linux Mint integration |
| **MATE** | ✅ Full Support | Traditional GNOME support |
| **i3/Sway** | ✅ Supported | Window manager compatibility |

#### System Integration
- **PulseAudio/PipeWire**: Audio playback and notification sounds
- **Systemd**: Service integration for autostart
- **D-Bus**: Inter-process communication integration
- **XDG**: Desktop entry and MIME type support

## Troubleshooting Linux Installation

### Common Installation Issues

#### Package Dependencies Missing
**Error**: Missing shared libraries or dependencies

**Solution**:
```bash
# Ubuntu/Debian - Install missing dependencies
sudo apt update
sudo apt install -f

# Fedora - Install missing dependencies
sudo dnf check-update
sudo dnf install -y oxide-browser

# Arch Linux - Install from AUR with dependencies
yay -S oxide-browser --needed

# Install specific missing libraries
sudo apt install libgtk-3-0 libappindicator3-1 librsvg2-2  # Ubuntu/Debian
sudo dnf install gtk3 libappindicator-gtk3 librsvg2       # Fedora
```

#### Permission Issues
**Error**: Permission denied when running OXIDE Browser

**Solution**:
```bash
# Make AppImage executable
chmod +x oxide-browser.AppImage

# Check file permissions
ls -la oxide-browser

# Run with proper permissions
sudo chown $USER:$USER ~/.local/share/applications/oxide-browser.desktop
chmod +x ~/.local/share/applications/oxide-browser.desktop
```

#### Graphics Driver Issues
**Error**: Graphics rendering problems or crashes

**Solution**:
```bash
# Check graphics driver status
lspci -k | grep -i vga
glxinfo | grep "OpenGL version"

# Install recommended drivers
# NVIDIA
sudo ubuntu-drivers autoinstall  # Ubuntu
sudo dnf install nvidia-driver   # Fedora

# AMD
sudo apt install mesa-vulkan-drivers libgl1-mesa-dri  # Ubuntu/Debian
sudo dnf install mesa-vulkan-drivers mesa-libGL       # Fedora

# Intel
sudo apt install mesa-va-drivers mesa-vdpau-drivers   # Ubuntu/Debian
sudo dnf install mesa-va-drivers mesa-vdpau-drivers   # Fedora
```

#### Wayland vs X11 Issues
**Error**: Display problems on Wayland or X11

**Solution**:
```bash
# Check current display server
echo $XDG_SESSION_TYPE

# Force X11 mode
OXIDE_BACKEND=x11 oxide-browser

# Or Wayland mode
OXIDE_BACKEND=wayland oxide-browser

# Check Wayland support
xdg-mime query default x-scheme-handler/http
```

### Performance Optimization

#### Memory Usage
```bash
# Monitor memory usage
ps aux | grep oxide
free -h

# Reduce memory usage
# In OXIDE settings:
# - Enable tab suspension
# - Reduce cache size
# - Limit background processes
```

#### CPU Optimization
```bash
# Check CPU usage
top -p $(pgrep oxide)

# Optimize CPU performance
# In OXIDE settings:
# - Set performance profile to "Balanced" or "Battery"
# - Limit AI processing to local-only
# - Reduce animation effects
```

#### Graphics Performance
```bash
# Check graphics acceleration
glxinfo | grep "direct rendering"

# Disable hardware acceleration if needed
OXIDE_GRAPHICS=software oxide-browser

# Force software rendering
export LIBGL_ALWAYS_SOFTWARE=1
oxide-browser
```

### Distribution-Specific Issues

#### Ubuntu/Debian
```bash
# Fix broken packages
sudo apt --fix-broken install

# Clear package cache
sudo apt clean && sudo apt autoclean

# Update system
sudo apt update && sudo apt upgrade
```

#### Fedora
```bash
# Fix DNF issues
sudo dnf clean all
sudo dnf makecache

# Update system
sudo dnf update
```

#### Arch Linux
```bash
# Fix AUR issues
yay -Syu --devel

# Clear cache
sudo pacman -Sc

# Update system
sudo pacman -Syu
```

## Uninstallation

### Package Manager Removal

```bash
# Ubuntu/Debian
sudo apt remove oxide-browser
sudo apt autoremove

# Fedora/CentOS/RHEL
sudo dnf remove oxide-browser
# or
sudo yum remove oxide-browser

# Arch Linux
sudo pacman -R oxide-browser

# openSUSE
sudo zypper remove oxide-browser
```

### Complete Removal (Advanced)
```bash
# Remove user data and configuration
rm -rf ~/.config/oxide-browser
rm -rf ~/.cache/oxide-browser
rm -rf ~/.local/share/oxide-browser

# Remove system-wide installation
sudo rm -rf /usr/local/bin/oxide-browser
sudo rm -rf /usr/share/applications/oxide-browser.desktop
sudo rm -rf /usr/share/icons/hicolor/*/apps/oxide-browser.*

# Remove repositories (Ubuntu/Debian)
sudo rm /etc/apt/sources.list.d/oxide-browser.list
sudo rm /usr/share/keyrings/oxide-browser.gpg

# Remove repositories (Fedora)
sudo rm /etc/yum.repos.d/oxide-browser.repo
```

## Enterprise Deployment

### Package Repository Setup
For organizations wanting to host OXIDE Browser packages:

```bash
# Set up internal package repository
# Ubuntu/Debian APT repository
mkdir -p /var/www/html/oxide/apt/dists/stable/main/binary-amd64
cp oxide-browser_*.deb /var/www/html/oxide/apt/dists/stable/main/binary-amd64/
apt-ftparchive release /var/www/html/oxide/apt/dists/stable/ > /var/www/html/oxide/apt/dists/stable/Release

# Configure internal DNS
echo "deb [trusted=yes] http://internal-repo/oxide/apt stable main" > /etc/apt/sources.list.d/oxide-internal.list
```

### Mass Deployment Scripts
```bash
#!/bin/bash
# Mass deployment script for Linux
for host in $(cat hosts.txt); do
    echo "Installing OXIDE Browser on $host"
    ssh $host "curl -fsSL https://packages.oxide.dev/gpg | sudo gpg --dearmor -o /usr/share/keyrings/oxide-browser.gpg"
    ssh $host "echo 'deb [signed-by=/usr/share/keyrings/oxide-browser.gpg] https://packages.oxide.dev/apt stable main' | sudo tee /etc/apt/sources.list.d/oxide-browser.list"
    ssh $host "sudo apt update && sudo apt install -y oxide-browser"
done
```

## Security Considerations

### Linux Security Features

#### AppArmor/SELinux
OXIDE Browser respects Linux security frameworks:
- **AppArmor**: Profile enforcement on supported distributions
- **SELinux**: Policy enforcement on RHEL/CentOS systems
- **Firejail**: Optional sandboxing support

#### System Permissions
- Runs with user permissions (no root required)
- Limited file system access
- Network access only through approved channels
- Secure memory allocation and handling

### Firewall Configuration
```bash
# UFW (Ubuntu/Debian)
sudo ufw allow out 80,443/tcp  # HTTP/HTTPS
sudo ufw allow out 53/udp      # DNS

# Firewalld (Fedora/CentOS)
sudo firewall-cmd --permanent --add-service=http
sudo firewall-cmd --permanent --add-service=https
sudo firewall-cmd --reload

# iptables
sudo iptables -A OUTPUT -p tcp --dport 80 -j ACCEPT
sudo iptables -A OUTPUT -p tcp --dport 443 -j ACCEPT
```

## Support

If you encounter issues during installation:

- **Documentation**: Check our [troubleshooting guide](../troubleshooting/common-issues.md)
- **Community Support**: [GitHub Discussions](https://github.com/oxide/browser/discussions)
- **Email Support**: [support@oxide.dev](mailto:support@oxide.dev)
- **Bug Reports**: [GitHub Issues](https://github.com/oxide/browser/issues)
- **Linux-specific**: [Linux Community Forum](https://community.oxide.dev/linux)

### Distribution-Specific Support
- **Ubuntu**: [Ubuntu Forums](https://ubuntuforums.org/)
- **Fedora**: [Fedora Project](https://ask.fedoraproject.org/)
- **Arch Linux**: [Arch Forums](https://bbs.archlinux.org/)
- **Debian**: [Debian Forums](https://forums.debian.net/)

---

**Next Steps**: After successful installation, check out our [Getting Started Guide](../user-guide/getting-started.md) to learn how to use OXIDE Browser effectively on your Linux system.