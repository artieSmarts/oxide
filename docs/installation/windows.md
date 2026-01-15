# Installing OXIDE Browser on Windows

This guide will walk you through installing OXIDE Browser on Windows 10 or later.

## System Requirements

### Minimum Requirements
- **Operating System**: Windows 10 (64-bit) or later
- **Processor**: Intel Core i3 / AMD Ryzen 3 or equivalent (x64 architecture)
- **Memory**: 4GB RAM (8GB recommended)
- **Storage**: 500MB available disk space
- **Graphics**: DirectX 11 compatible graphics card
- **Network**: Internet connection for initial setup and updates

### Recommended Requirements (for full AI features)
- **Operating System**: Windows 11 (64-bit)
- **Processor**: Intel Core i5 / AMD Ryzen 5 or better
- **Memory**: 16GB RAM or more
- **Storage**: 2GB available disk space
- **Graphics**: Dedicated graphics card (NVIDIA GTX 1060 / AMD RX 580 or better)
- **Network**: High-speed internet connection

## Installation Methods

### Method 1: Direct Download (Recommended)

1. **Download the Installer**
   - Visit [https://github.com/oxide/browser/releases](https://github.com/oxide/browser/releases)
   - Download the latest `oxide-browser-windows-x64.exe` installer
   - The installer is approximately 80-120MB

2. **Run the Installer**
   - Right-click the downloaded file and select "Run as administrator"
   - If Windows shows a security warning, click "More info" then "Run anyway"
   - The installer will extract and install OXIDE Browser

3. **Installation Process**
   - Choose installation directory (default: `C:\Program Files\OXIDE Browser\`)
   - Select optional shortcuts (Desktop, Start Menu, Taskbar)
   - Click "Install" to begin installation
   - Wait for installation to complete (usually 1-2 minutes)

4. **First Launch**
   - Click "Launch OXIDE Browser" when installation completes
   - Allow Windows Defender to permit the application through firewall
   - Follow the welcome wizard for initial setup

### Method 2: Windows Package Manager (WinGet)

If you have Windows Package Manager installed:

```powershell
# Install OXIDE Browser
winget install Oxide.Browser

# Or install with specific version
winget install Oxide.Browser --version 1.0.0
```

### Method 3: Chocolatey Package Manager

If you have Chocolatey installed:

```powershell
# Install OXIDE Browser
choco install oxide-browser

# Or install with specific version
choco install oxide-browser --version=1.0.0
```

### Method 4: Build from Source

For developers who want to build OXIDE from source:

1. **Install Rust**
   ```powershell
   # Download and install Rust from https://rustup.rs/
   # Or install via Chocolatey:
   choco install rust
   ```

2. **Install Build Tools**
   ```powershell
   # Install Visual Studio Build Tools or Visual Studio Community
   # Ensure "Desktop development with C++" workload is selected
   ```

3. **Clone and Build**
   ```powershell
   git clone https://github.com/oxide/browser.git
   cd browser
   
   # Build release version
   cargo build --release
   
   # Run the browser
   .\target\release\oxide.exe
   ```

## Post-Installation Setup

### Initial Configuration

1. **Privacy Settings**
   - Choose your privacy level (Standard, Enhanced, Maximum)
   - Review and accept the privacy policy
   - Configure local data encryption (recommended)

2. **Import Data**
   - Import bookmarks from Chrome, Firefox, Edge, or Safari
   - Import browsing history (optional)
   - Import saved passwords (encrypted)

3. **AI Assistant Setup**
   - Enable AI features (recommended for full functionality)
   - Configure local AI processing preferences
   - Set up voice commands (optional)

4. **Performance Optimization**
   - Run the hardware detection wizard
   - Choose performance profile based on your system
   - Configure hardware acceleration settings

### Windows-Specific Features

#### Windows Defender Integration
OXIDE Browser integrates seamlessly with Windows Defender:
- Automatic exclusion from real-time scanning (recommended for performance)
- SmartScreen protection for downloaded content
- Controlled folder access for secure downloads

#### Windows Hello Support
For enhanced security:
- Biometric authentication for OXIDE profiles
- Windows Hello PIN for quick unlock
- Integration with Windows credential manager

#### Taskbar and Start Menu
- Pin OXIDE to taskbar for quick access
- Add to Start Menu for easy discovery
- Configure taskbar jump lists for recent sites

## Troubleshooting Windows Installation

### Common Installation Issues

#### "This app can't run on your PC" Error
**Cause**: Architecture mismatch (trying to run 64-bit on 32-bit Windows)

**Solution**:
1. Verify you're running 64-bit Windows 10/11
2. Download the correct installer for your architecture
3. Check system type: Settings > System > About > System type

#### Installation Fails with "Access Denied"
**Cause**: Insufficient permissions or antivirus interference

**Solution**:
1. Run installer as Administrator
2. Temporarily disable real-time antivirus protection
3. Add installation directory to antivirus exclusions
4. Ensure Windows Defender isn't blocking the installation

#### "Missing Visual C++ Runtime" Error
**Cause**: Visual C++ redistributables not installed

**Solution**:
1. Download and install Microsoft Visual C++ Redistributable
2. Install both x64 and x86 versions if unsure
3. Restart computer after installation
4. Retry OXIDE installation

#### Browser Won't Start After Installation
**Cause**: Windows Defender SmartScreen or firewall blocking

**Solution**:
1. Check Windows Defender SmartScreen notifications
2. Allow OXIDE through Windows Firewall
3. Add OXIDE to Windows Defender exclusions
4. Try running as Administrator

### Performance Issues

#### High CPU Usage
**Solution**:
1. Check Windows Task Manager for resource usage
2. Disable hardware acceleration in OXIDE settings
3. Reduce AI processing to local-only mode
4. Close unnecessary browser tabs

#### High Memory Usage
**Solution**:
1. Enable tab suspension in OXIDE settings
2. Reduce cache size in browser preferences
3. Restart browser regularly to clear memory
4. Consider upgrading RAM if consistently high usage

#### Graphics Issues
**Solution**:
1. Update graphics drivers to latest version
2. Disable hardware acceleration temporarily
3. Try different graphics backend in OXIDE settings
4. Check Windows Graphics settings for performance mode

### Windows Version Compatibility

| Windows Version | Status | Notes |
|----------------|---------|--------|
| Windows 10 (64-bit) | ✅ Full Support | Version 1903 or later recommended |
| Windows 11 (64-bit) | ✅ Full Support | Optimized for Windows 11 features |
| Windows Server 2019 | ✅ Supported | Server edition support |
| Windows Server 2022 | ✅ Supported | Latest server features |
| Windows 10 (32-bit) | ❌ Not Supported | Requires 64-bit architecture |
| Windows 8/8.1 | ❌ Not Supported | Upgrade to Windows 10+ |

## Uninstallation

### Standard Uninstallation
1. Go to Settings > Apps > Apps & features
2. Find "OXIDE Browser" in the list
3. Click "Uninstall"
4. Follow the uninstallation prompts

### Complete Removal (Advanced)
```powershell
# Run as Administrator to remove all OXIDE data
Remove-Item -Path "$env:LOCALAPPDATA\Oxide" -Recurse -Force
Remove-Item -Path "$env:APPDATA\Oxide" -Recurse -Force
Remove-Item -Path "HKCU:\Software\Oxide" -Recurse -Force
```

## Windows Integration Tips

### File Associations
OXIDE can handle various file types:
- `.html`, `.htm` - HTML files
- `.pdf` - PDF documents
- `.webp`, `.png`, `.jpg` - Image files
- Custom protocol handlers for web apps

### Default Browser Setup
To make OXIDE your default browser:
1. Open OXIDE Browser
2. Go to Settings > General
3. Click "Set as default browser"
4. Follow Windows prompts to complete setup

### Enterprise Deployment
For organizations deploying OXIDE across multiple Windows machines:

1. **Group Policy Deployment**
   ```powershell
   # Silent installation for enterprise deployment
   oxide-browser-windows-x64.exe /S /D=C:\Program Files\OXIDE Browser
   ```

2. **MSI Package Deployment**
   - Use Windows Installer MSI package for SCCM/Intune deployment
   - Configure enterprise settings via Group Policy templates
   - Set up centralized update management

## Support

If you encounter issues during installation:

- **Documentation**: Check our [troubleshooting guide](../troubleshooting/common-issues.md)
- **Community Support**: [GitHub Discussions](https://github.com/oxide/browser/discussions)
- **Email Support**: [support@oxide.dev](mailto:support@oxide.dev)
- **Bug Reports**: [GitHub Issues](https://github.com/oxide/browser/issues)

---

**Next Steps**: After successful installation, check out our [Getting Started Guide](../user-guide/getting-started.md) to learn how to use OXIDE Browser effectively.