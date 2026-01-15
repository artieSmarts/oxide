# Common Issues and Solutions

This guide covers the most frequently encountered issues with OXIDE Browser and their solutions.

## Table of Contents

- [Installation Issues](#installation-issues)
- [Performance Problems](#performance-problems)
- [Security and Privacy Concerns](#security-and-privacy-concerns)
- [AI Assistant Issues](#ai-assistant-issues)
- [Website Compatibility](#website-compatibility)
- [Sync and Data Issues](#sync-and-data-issues)
- [Graphics and Display Issues](#graphics-and-display-issues)
- [Network and Connectivity](#network-and-connectivity)
- [Accessibility Problems](#accessibility-problems)

## Installation Issues

### "This app can't run on your PC" (Windows)

**Symptoms**: Error message when trying to run OXIDE Browser installer

**Causes**:
- 32-bit Windows trying to run 64-bit installer
- Corrupted installer download
- Windows Defender blocking the application

**Solutions**:
1. **Verify System Architecture**
   - Press `Win + R`, type `msinfo32`, press Enter
   - Check "System Type" - should show "x64-based PC"
   - Download the correct installer for your architecture

2. **Re-download Installer**
   - Download fresh installer from official releases
   - Verify file integrity with checksum if available
   - Try different download mirror

3. **Windows Defender Issues**
   - Temporarily disable real-time protection
   - Add installer to Windows Defender exclusions
   - Run installer as Administrator

### "Cannot be opened because it is from an unidentified developer" (macOS)

**Symptoms**: macOS security warning preventing OXIDE Browser from opening

**Solutions**:
1. **Right-click Method**:
   - Right-click OXIDE Browser application
   - Select "Open" from context menu
   - Click "Open" in the security dialog

2. **System Preferences**:
   - Go to System Preferences > Security & Privacy
   - Under "General" tab, click "Allow apps downloaded from: App Store and identified developers"
   - If still blocked, click "Open Anyway" button

3. **Terminal Method**:
   ```bash
   sudo xattr -rd com.apple.quarantine /Applications/OXIDE\ Browser.app
   ```

### Package Manager Installation Failures (Linux)

**Symptoms**: Package manager reports missing dependencies or conflicts

**Ubuntu/Debian**:
```bash
# Fix broken dependencies
sudo apt --fix-broken install
sudo apt update

# Clear and retry
sudo apt clean
sudo apt autoremove
sudo apt update && sudo apt install oxide-browser
```

**Fedora**:
```bash
# Clean DNF cache
sudo dnf clean all
sudo dnf makecache

# Fix dependency issues
sudo dnf check
sudo dnf distro-sync
sudo dnf install oxide-browser
```

**Arch Linux**:
```bash
# Update system and install dependencies
sudo pacman -Syu

# Install from AUR with dependency resolution
yay -S oxide-browser --needed
```

## Performance Problems

### High CPU Usage

**Symptoms**: OXIDE Browser consistently uses high CPU percentage, causing system slowdown

**Solutions**:

1. **Hardware Acceleration**:
   - Go to Settings > Advanced > System
   - Disable "Use hardware acceleration when available"
   - Restart OXIDE Browser

2. **AI Processing Settings**:
   - Go to Settings > AI Assistant
   - Set AI processing to "Local Only"
   - Disable background AI processing

3. **Tab Management**:
   - Enable automatic tab suspension
   - Limit number of open tabs
   - Close unused tabs regularly

4. **Performance Profile**:
   - Go to Settings > Performance
   - Switch to "Balanced" or "Battery" profile
   - Disable unnecessary animations

### High Memory Usage

**Symptoms**: OXIDE Browser uses excessive RAM, causing system to become sluggish

**Solutions**:

1. **Cache Settings**:
   - Go to Settings > Privacy & Security > Storage
   - Reduce cache size to 250MB or less
   - Enable automatic cache clearing

2. **Tab Suspension**:
   - Settings > Tabs > Enable "Suspend inactive tabs"
   - Set suspension timeout to 5 minutes
   - Enable memory pressure warnings

3. **Background Processes**:
   - Settings > Advanced > System
   - Disable "Continue running background apps when OXIDE Browser is closed"
   - Limit background sync operations

### Slow Startup Time

**Symptoms**: OXIDE Browser takes a long time to launch

**Solutions**:

1. **Disable Startup Features**:
   - Settings > On startup
   - Uncheck "Restore tabs from previous session"
   - Set startup page to "Blank page"

2. **Extension Management**:
   - Review and disable unnecessary extensions
   - Remove unused extensions completely
   - Check extension resource usage

3. **Profile Optimization**:
   - Create a new profile for testing
   - Import data gradually rather than all at once
   - Regular profile cleanup

## Security and Privacy Concerns

### Certificate Warnings

**Symptoms**: "Your connection is not secure" warnings on legitimate websites

**Solutions**:

1. **System Time**:
   - Verify system date and time are correct
   - Automatic time sync should be enabled
   - Check timezone settings

2. **Certificate Store**:
   - Update system certificates
   - Windows: Update Windows Root Certificates
   - macOS: Install updated certificates through System Update
   - Linux: Update ca-certificates package

3. **OXIDE Settings**:
   - Settings > Privacy & Security > Certificates
   - Enable "Check for server certificate revocation"
   - Disable "Warn on certificate errors" temporarily for testing

### Privacy Settings Not Working

**Symptoms**: Privacy features don't seem to be protecting data as expected

**Solutions**:

1. **Privacy Profile**:
   - Ensure correct privacy profile is selected
   - Restart OXIDE Browser after changing privacy settings
   - Verify settings are saved properly

2. **Tracking Protection**:
   - Settings > Privacy & Security > Tracking Protection
   - Enable "Block tracking cookies"
   - Enable "Block fingerprinting"

3. **Data Collection**:
   - Settings > Privacy & Security > Data Collection
   - Disable all optional data collection
   - Clear existing collected data

## AI Assistant Issues

### AI Assistant Not Responding

**Symptoms**: AI Assistant doesn't respond to queries or shows errors

**Solutions**:

1. **Check AI Settings**:
   - Settings > AI Assistant > Enable AI features
   - Verify internet connection for cloud processing
   - Check local AI processing is enabled if preferred

2. **Clear AI Data**:
   - Settings > AI Assistant > Clear conversation history
   - Restart OXIDE Browser
   - Test with simple queries first

3. **Performance Impact**:
   - Check if AI processing is overwhelming system resources
   - Switch to "Local Only" mode if experiencing slowdowns
   - Limit conversation history size

### AI Responses Are Slow

**Symptoms**: AI Assistant takes too long to generate responses

**Solutions**:

1. **Processing Mode**:
   - Switch to "Local Only" for faster responses
   - Disable "Learn from conversations" if not needed
   - Reduce AI model complexity in settings

2. **Network Issues**:
   - Check internet connection speed
   - Try different DNS servers
   - Disable VPN temporarily to test

3. **Hardware Limitations**:
   - Close other resource-intensive applications
   - Enable hardware acceleration
   - Consider upgrading RAM for complex AI tasks

## Website Compatibility

### Website Not Loading Properly

**Symptoms**: Websites appear broken, have missing elements, or don't function correctly

**Solutions**:

1. **JavaScript Issues**:
   - Enable JavaScript in Settings > Privacy & Security
   - Check for JavaScript errors in Developer Console
   - Disable conflicting extensions

2. **Compatibility Mode**:
   - Try enabling "Legacy website compatibility"
   - Settings > Advanced > Compatibility
   - Add problematic sites to compatibility list

3. **Cache Problems**:
   - Clear browser cache for the specific site
   - Disable cache for problematic sites
   - Try incognito/private mode

### Video/Audio Not Playing

**Symptoms**: Media content doesn't play or shows error messages

**Solutions**:

1. **Codec Support**:
   - Update system media codecs
   - Check hardware acceleration settings
   - Enable "Use hardware acceleration for video"

2. **Site Permissions**:
   - Check site permissions for media access
   - Enable autoplay for the website
   - Check microphone/camera permissions

3. **DRM Content**:
   - Install Widevine/PlayReady if required
   - Check if site requires specific DRM support
   - Update OXIDE Browser to latest version

## Sync and Data Issues

### Bookmarks Not Syncing

**Symptoms**: Bookmarks don't appear on other devices or are missing after sync

**Solutions**:

1. **Sync Settings**:
   - Settings > Sync > Enable bookmark sync
   - Verify sync is enabled for all devices
   - Check sync status indicator

2. **Account Issues**:
   - Sign out and sign back in to sync account
   - Verify account permissions
   - Check for sync conflicts

3. **Data Conflicts**:
   - Resolve sync conflicts manually
   - Choose which device's data to keep
   - Clear sync cache if corrupted

### History Not Syncing

**Symptoms**: Browsing history doesn't sync between devices

**Solutions**:

1. **History Settings**:
   - Settings > Privacy & Security > History
   - Enable "Sync browsing history"
   - Check retention settings

2. **Privacy Settings**:
   - Ensure history sync isn't disabled by privacy profile
   - Check if maximum privacy settings are blocking sync
   - Verify sync permissions

3. **Storage Issues**:
   - Check available sync storage quota
   - Clear old history data if storage is full
   - Compress history data if supported

## Graphics and Display Issues

### Screen Flickering

**Symptoms**: Screen flickers or shows visual artifacts when using OXIDE Browser

**Solutions**:

1. **Hardware Acceleration**:
   - Disable hardware acceleration
   - Switch graphics backend
   - Update graphics drivers

2. **Display Settings**:
   - Check monitor refresh rate compatibility
   - Disable vsync if causing issues
   - Adjust display scaling settings

3. **Window Management**:
   - Try windowed mode instead of fullscreen
   - Disable hardware-accelerated compositing
   - Reset window position and size

### Poor Video Performance

**Symptoms**: Videos stutter, lag, or have poor quality

**Solutions**:

1. **Hardware Acceleration**:
   - Enable hardware acceleration for video
   - Update graphics drivers
   - Check GPU compatibility

2. **Video Settings**:
   - Reduce video quality temporarily
   - Disable hardware decoding if causing issues
   - Adjust buffer settings

3. **System Resources**:
   - Close other applications
   - Free up system memory
   - Check CPU usage during video playback

## Network and Connectivity

### Can't Connect to Websites

**Symptoms**: Websites fail to load or show connection errors

**Solutions**:

1. **Network Settings**:
   - Check internet connection
   - Try different DNS servers (8.8.8.8, 1.1.1.1)
   - Disable VPN temporarily

2. **Firewall Issues**:
   - Check firewall settings
   - Allow OXIDE Browser through firewall
   - Add OXIDE to antivirus exclusions

3. **Proxy Settings**:
   - Check proxy configuration
   - Disable proxy if not needed
   - Try direct connection

### Slow Loading Times

**Symptoms**: Websites load slowly despite good internet connection

**Solutions**:

1. **Cache Settings**:
   - Clear browser cache
   - Adjust cache size limits
   - Enable predictive loading

2. **Connection Optimization**:
   - Enable HTTP/2 and HTTP/3
   - Use DNS over HTTPS
   - Optimize connection pooling

3. **Extension Conflicts**:
   - Disable extensions temporarily
   - Check for ad blockers causing issues
   - Remove conflicting extensions

## Accessibility Problems

### Screen Reader Not Working

**Symptoms**: Screen reader doesn't read OXIDE Browser content properly

**Solutions**:

1. **Accessibility Settings**:
   - Settings > Accessibility > Enable accessibility features
   - Configure screen reader integration
   - Enable keyboard navigation

2. **System Integration**:
   - Update screen reader software
   - Check system accessibility settings
   - Restart OXIDE Browser after changes

3. **Site-Specific Issues**:
   - Check if website has accessibility issues
   - Try different rendering modes
   - Contact website administrators

### Keyboard Navigation Problems

**Symptoms**: Can't navigate OXIDE Browser interface using keyboard

**Solutions**:

1. **Focus Management**:
   - Enable keyboard navigation mode
   - Check tab order settings
   - Use Tab/Shift+Tab for navigation

2. **Shortcut Keys**:
   - Verify keyboard shortcuts are enabled
   - Check for conflicting system shortcuts
   - Customize shortcuts if needed

3. **Accessibility Profiles**:
   - Switch to accessibility-friendly profile
   - Enable high contrast mode
   - Increase font sizes

## Getting Additional Help

### Collecting Information for Support

Before seeking help, gather this information:

1. **System Information**:
   - Operating system and version
   - OXIDE Browser version
   - Hardware specifications (CPU, RAM, GPU)

2. **Error Details**:
   - Exact error messages
   - Steps to reproduce the issue
   - When the issue started

3. **Settings**:
   - Privacy profile settings
   - Performance profile settings
   - Enabled extensions

### Contacting Support

- **Email**: [support@oxide.dev](mailto:support@oxide.dev)
- **GitHub Issues**: [Report bugs](https://github.com/oxide/browser/issues)
- **Community Forum**: [GitHub Discussions](https://github.com/oxide/browser/discussions)
- **Documentation**: [Full documentation](../)

### Emergency Troubleshooting

If OXIDE Browser won't start at all:

1. **Safe Mode**:
   - Start OXIDE with `--safe-mode` flag
   - Disable all extensions temporarily
   - Reset to default settings

2. **Profile Reset**:
   - Create new user profile
   - Import data gradually
   - Identify problematic settings

3. **Clean Reinstall**:
   - Uninstall OXIDE Browser completely
   - Clear all user data
   - Fresh installation

---

**Note**: If none of these solutions work, please contact our support team with detailed information about your issue. Include system specifications, error messages, and steps you've already tried.