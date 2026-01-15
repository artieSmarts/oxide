# Installing OXIDE Browser on macOS

This guide will walk you through installing OXIDE Browser on macOS 10.15 (Catalina) or later.

## System Requirements

### Minimum Requirements
- **Operating System**: macOS 10.15 (Catalina) or later
- **Processor**: Intel Core i3 / Apple M1 or better
- **Memory**: 4GB RAM (8GB recommended)
- **Storage**: 500MB available disk space
- **Graphics**: Metal-compatible graphics card (built-in on most Macs)
- **Network**: Internet connection for initial setup and updates

### Recommended Requirements (for full AI features)
- **Operating System**: macOS 12.0 (Monterey) or later
- **Processor**: Apple M1 Pro/Max or Intel Core i5/i7
- **Memory**: 16GB RAM or more
- **Storage**: 2GB available disk space
- **Graphics**: Apple M1/M2 GPU or dedicated graphics card (Intel iGPU also supported)
- **Network**: High-speed internet connection for cloud AI features

### Apple Silicon vs Intel
OXIDE Browser is optimized for both Intel and Apple Silicon Macs:
- **Apple Silicon (M1/M2/M3)**: Native ARM64 support with excellent performance
- **Intel Macs**: Full x64 support with hardware acceleration
- **Universal Binary**: Single installer works on both architectures

## Installation Methods

### Method 1: Direct Download (Recommended)

1. **Download the DMG**
   - Visit [https://github.com/oxide/browser/releases](https://github.com/oxide/browser/releases)
   - Download the latest `oxide-browser-macos-universal.dmg` file
   - The DMG is approximately 75-110MB

2. **Mount and Install**
   - Double-click the downloaded DMG file to mount it
   - Drag OXIDE Browser to the Applications folder
   - Wait for the copy to complete
   - Unmount the DMG by dragging it to the Trash

3. **First Launch**
   - Open Applications folder and double-click OXIDE Browser
   - If macOS shows "OXIDE Browser cannot be opened because it is from an unidentified developer":
     - Right-click OXIDE Browser and select "Open"
     - Click "Open" in the security dialog
   - Allow OXIDE through macOS firewall when prompted
   - Follow the welcome wizard for initial setup

### Method 2: Homebrew Package Manager

If you have Homebrew installed:

```bash
# Add the OXIDE Browser tap (if required)
brew tap oxide/browser

# Install OXIDE Browser
brew install --cask oxide-browser

# Or install specific version
brew install --cask oxide-browser@1.0.0
```

### Method 3: MacPorts Package Manager

If you have MacPorts installed:

```bash
# Install OXIDE Browser
sudo port install oxide-browser

# Install specific version
sudo port install oxide-browser @1.0.0
```

### Method 4: Build from Source

For developers who want to build OXIDE from source:

1. **Install Rust**
   ```bash
   # Install Rust using rustup
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   
   # Or install via Homebrew
   brew install rust
   ```

2. **Install Build Dependencies**
   ```bash
   # Install Xcode Command Line Tools
   xcode-select --install
   
   # Install additional dependencies via Homebrew
   brew install cmake pkg-config
   ```

3. **Clone and Build**
   ```bash
   git clone https://github.com/oxide/browser.git
   cd browser
   
   # Build release version
   cargo build --release
   
   # Run the browser
   ./target/release/oxide
   ```

## Post-Installation Setup

### Initial Configuration

1. **Privacy Settings**
   - Choose your privacy level (Standard, Enhanced, Maximum)
   - Review and accept the privacy policy
   - Enable local data encryption (recommended for security)

2. **Import Data**
   - Import bookmarks from Safari, Chrome, or Firefox
   - Import browsing history (optional)
   - Import saved passwords from Keychain or other managers

3. **AI Assistant Setup**
   - Enable AI features for enhanced browsing experience
   - Configure local AI processing preferences
   - Set up voice commands using macOS Speech Recognition

4. **Performance Optimization**
   - Run the hardware detection wizard
   - Choose performance profile based on your Mac
   - Configure Metal/Accelerated graphics settings

### macOS-Specific Features

#### Touch Bar Support (MacBook Pro)
OXIDE Browser includes Touch Bar integration:
- Back/Forward navigation buttons
- Tab switching gestures
- AI Assistant quick access
- Address bar quick actions

#### Spotlight Integration
- Search OXIDE bookmarks and history from Spotlight
- Quick browser launch with specific URLs
- Recent sites integration

#### Notification Center Widgets
- Add OXIDE quick actions to Notification Center
- Recent tabs widget
- AI assistant interaction widget

#### Siri Shortcuts
Integrate OXIDE with Siri for voice control:
- "Hey Siri, open OXIDE"
- "Hey Siri, search for [topic] in OXIDE"
- "Hey Siri, open my favorite sites in OXIDE"

## Troubleshooting macOS Installation

### Common Installation Issues

#### "Cannot be opened because it is from an unidentified developer"
**Cause**: macOS security settings block unsigned applications

**Solution**:
1. Right-click OXIDE Browser in Applications folder
2. Select "Open" from the context menu
3. Click "Open" in the security dialog
4. Alternatively: System Preferences > Security & Privacy > General > Allow apps downloaded from: App Store and identified developers

#### "LSOpenURLsWithRole() failed with error -10810"
**Cause**: Application corruption or permission issues

**Solution**:
1. Download a fresh copy of the DMG
2. Remove OXIDE Browser from Applications folder
3. Reinstall following the standard process
4. Reset Launch Services database: `sudo /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -kill -r -domain local -domain system -domain user`

#### High CPU Usage on Apple Silicon Macs
**Cause**: Native ARM64 code may use different optimization paths

**Solution**:
1. Check Activity Monitor for resource usage
2. Disable hardware acceleration temporarily
3. Set AI processing to local-only mode
4. Restart OXIDE Browser to reset optimization cache

#### Graphics Performance Issues
**Cause**: Metal framework or GPU driver compatibility

**Solution**:
1. Update macOS to latest version
2. Update graphics drivers (automatic with macOS updates)
3. Disable Metal acceleration in OXIDE settings
4. Try different graphics backend options

### Performance Optimization for Mac

#### Apple Silicon Optimization
```bash
# Check if OXIDE is running natively or via Rosetta
file /Applications/OXIDE\ Browser.app/Contents/MacOS/OXIDE\ Browser

# For optimal performance, ensure native ARM64 execution
# OXIDE Browser automatically detects and optimizes for Apple Silicon
```

#### Memory Management
- OXIDE Browser automatically manages memory efficiently on macOS
- Enable automatic tab suspension for better memory usage
- Configure cache size based on available storage
- Use Activity Monitor to monitor memory usage patterns

#### Battery Optimization
OXIDE Browser includes battery-aware features:
- Automatic GPU switching on MacBook Pro
- Reduced CPU usage when on battery power
- Intelligent tab suspension for idle tabs
- Dark mode reduces power consumption on OLED displays

### macOS Version Compatibility

| macOS Version | Intel Support | Apple Silicon | Notes |
|---------------|---------------|---------------|--------|
| macOS 10.15 (Catalina) | ✅ Full | ✅ Full | Minimum supported version |
| macOS 11.0 (Big Sur) | ✅ Full | ✅ Full | Native M1 support |
| macOS 12.0 (Monterey) | ✅ Full | ✅ Full | Optimized features |
| macOS 13.0 (Ventura) | ✅ Full | ✅ Full | Latest optimizations |
| macOS 14.0 (Sonoma) | ✅ Full | ✅ Full | Best performance |
| macOS 15.0 (Sequoia) | ✅ Full | ✅ Full | Latest features |

## Security Considerations

### macOS Security Features

#### Gatekeeper Integration
OXIDE Browser works seamlessly with macOS Gatekeeper:
- Automatic code signing verification
- Quarantine attribute handling
- Security system integration

#### Keychain Integration
- Secure password storage integration
- Biometric authentication (Touch ID/Face ID) support
- iCloud Keychain synchronization

#### Sandboxing
OXIDE Browser is fully sandboxed on macOS:
- Limited file system access
- Network access only through approved channels
- Memory protection and process isolation
- Secure coding practices enforced by macOS

### Privacy Protection
- OXIDE Browser requests minimal permissions
- Local data processing when possible
- No background data collection
- Transparent privacy controls

## Uninstallation

### Standard Uninstallation
1. Open Applications folder
2. Drag OXIDE Browser to the Trash
3. Empty Trash to complete removal
4. Remove preferences: `rm ~/Library/Preferences/com.oxide.browser.plist`

### Complete Removal (Advanced)
```bash
# Remove all OXIDE Browser data and preferences
rm -rf ~/Library/Application\ Support/Oxide
rm -rf ~/Library/Caches/com.oxide.browser
rm -rf ~/Library/Preferences/com.oxide.browser.plist
rm -rf ~/Library/Safari/LocalStorage/com.oxide.browser.*
rm -rf ~/Library/Safari/Databases/com.oxide.browser.*
rm -rf ~/Library/Safari/SessionStorage/com.oxide.browser.*
```

### Resetting OXIDE Browser Data
To reset OXIDE Browser while keeping the application:
```bash
# Reset to factory defaults
rm -rf ~/Library/Application\ Support/Oxide
rm -rf ~/Library/Caches/com.oxide.browser
rm -rf ~/Library/Preferences/com.oxide.browser.plist
```

## Enterprise Deployment

### Managed Deployment
For organizations deploying OXIDE across multiple Macs:

1. **MDM (Mobile Device Management)**
   - Deploy via Jamf Pro, Microsoft Intune, or other MDM solutions
   - Configure enterprise settings through configuration profiles
   - Set up automatic updates and management

2. **Configuration Profiles**
   ```xml
   <!-- Example configuration profile for enterprise deployment -->
   <plist version="1.0">
   <dict>
       <key>PayloadContent</key>
       <array>
           <dict>
               <key>PayloadType</key>
               <string>com.oxide.browser</string>
               <key>PayloadVersion</key>
               <integer>1</integer>
               <key>PrivacyLevel</key>
               <string>Enhanced</string>
               <key>UpdateChannel</key>
               <string>stable</string>
           </dict>
       </array>
   </dict>
   </plist>
   ```

3. **Scripts for Mass Deployment**
   ```bash
   # Deploy OXIDE Browser to multiple Macs
   for mac in $(cat mac_list.txt); do
       scp oxide-browser-macos-universal.dmg $mac:/tmp/
       ssh $mac "hdiutil attach /tmp/oxide-browser-macos-universal.dmg && cp -R '/Volumes/OXIDE Browser/OXIDE Browser.app' /Applications/"
   done
   ```

## Apple Ecosystem Integration

### iCloud Sync
OXIDE Browser integrates with iCloud for seamless sync:
- Bookmarks synchronization across Apple devices
- Reading list sync (when available)
- Password sync through iCloud Keychain
- Tabs sync across Apple devices

### Continuity Features
- Handoff: Start browsing on iPhone/iPad, continue on Mac
- Universal Clipboard: Copy/paste between OXIDE and other apps
- AirDrop: Share URLs and content between devices
- iPhone/Mac integration for phone calls and messages

### Accessibility
OXIDE Browser supports macOS accessibility features:
- VoiceOver screen reader compatibility
- Switch Control support
- Sticky Keys and Slow Keys integration
- High Contrast and Reduce Motion settings
- Voice Control integration

## Support

If you encounter issues during installation:

- **Documentation**: Check our [troubleshooting guide](../troubleshooting/common-issues.md)
- **Community Support**: [GitHub Discussions](https://github.com/oxide/browser/discussions)
- **Email Support**: [support@oxide.dev](mailto:support@oxide.dev)
- **Bug Reports**: [GitHub Issues](https://github.com/oxide/browser/issues)
- **Apple Community**: [Apple Support Communities](https://discussions.apple.com/)

---

**Next Steps**: After successful installation, check out our [Getting Started Guide](../user-guide/getting-started.md) to learn how to use OXIDE Browser effectively on your Mac.