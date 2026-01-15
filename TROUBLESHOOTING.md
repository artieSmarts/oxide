# Oxide Troubleshooting Guide

This guide helps you resolve common issues with Oxide browser. Find your problem below and follow the step-by-step solutions.

## Quick Diagnostics

Before diving into specific solutions, try these quick fixes:

1. **Restart Oxide**: Close and reopen the browser
2. **Update Oxide**: Check for the latest version
3. **Clear Cache**: Settings → Privacy → Clear Browsing Data
4. **Disable Extensions**: Turn off built-in enhancements temporarily
5. **Safe Mode**: Start Oxide with `--safe-mode` flag

---

## Installation Issues

### Windows Installation Problems

#### "Windows protected your PC" / SmartScreen Warning
**Symptoms:** Windows shows "Windows protected your PC" message during installation.

**Solutions:**
1. Click "More info" in the warning dialog
2. Click "Run anyway"
3. If that doesn't work:
   - Right-click the installer
   - Select "Properties"
   - Go to "Digital Signatures" tab
   - Select signature and click "Details"
   - Click "View Certificate"
   - Install the certificate
   - Try running the installer again

#### "This app can't run on your PC"
**Symptoms:** Error message about incompatible architecture.

**Solutions:**
1. **Check your system architecture:**
   - Right-click "This PC" → Properties
   - Look for "System type: x64" or "x86"
   
2. **Download the correct version:**
   - x64 systems: Download "Oxide-Setup-x64.exe"
   - x86 systems: Download "Oxide-Setup-x86.exe" (if available)

3. **Compatibility mode:**
   - Right-click installer → Properties → Compatibility
   - Check "Run this program in compatibility mode"
   - Select Windows 8 or Windows 10
   - Apply and try again

#### Installation fails with "Access Denied"
**Symptoms:** Installation stops with permission errors.

**Solutions:**
1. **Run as administrator:**
   - Right-click installer → "Run as administrator"
   - Click "Yes" when prompted
   
2. **Disable antivirus temporarily:**
   - Disable real-time protection
   - Try installation again
   - Re-enable protection after installation
   
3. **Check antivirus exclusions:**
   - Add the installer to antivirus exclusions
   - Add Oxide installation directory to exclusions

#### Missing Visual C++ Redistributable
**Symptoms:** Installation fails with VCRUNTIME error.

**Solutions:**
1. **Download and install Microsoft Visual C++ Redistributable:**
   - Visit: https://docs.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist
   - Download both x64 and x86 versions
   - Install both versions
   - Retry Oxide installation

2. **Manual installation:**
   ```cmd
   # Download latest redistributable installer
   # Run as administrator
   vcredist_x64.exe /quiet /norestart
   ```

### macOS Installation Problems

#### "Oxide is damaged and can't be opened"
**Symptoms:** macOS shows "Oxide is damaged" when trying to open.

**Solutions:**
1. **Remove quarantine attribute:**
   ```bash
   # Open Terminal and run:
   sudo xattr -rd com.apple.quarantine /Applications/Oxide.app
   ```

2. **Allow in Security & Privacy:**
   - Go to System Preferences → Security & Privacy
   - Under "General" tab, click "Open Anyway" next to Oxide
   - Enter admin password when prompted

#### "Can't verify developer"
**Symptoms:** macOS says "Oxide cannot be verified because it is from an unidentified developer."

**Solutions:**
1. **Gatekeeper bypass:**
   - System Preferences → Security & Privacy
   - Click "Open Anyway" button
   - Confirm by clicking "Open"

2. **Terminal command:**
   ```bash
   sudo spctl --master-disable
   # Then try opening Oxide again
   sudo spctl --master-enable
   ```

#### "No space left on device"
**Symptoms:** Installation fails due to insufficient disk space.

**Solutions:**
1. **Free up space:**
   - Apple Menu → About This Mac → Storage
   - Clear cache and temporary files
   - Move large files to external storage
   - Empty Trash
   
2. **Minimum space requirements:**
   - Installation: ~200MB
   - Browser data: 500MB+ (grows over time)
   - Recommended: 2GB+ free space

### Linux Installation Problems

#### AppImage won't run
**Symptoms:** Double-clicking AppImage does nothing or shows errors.

**Solutions:**
1. **Make executable:**
   ```bash
   chmod +x Oxide-Linux.AppImage
   ./Oxide-Linux.AppImage
   ```

2. **Install FUSE (Filesystem in Userspace):**
   ```bash
   # Ubuntu/Debian:
   sudo apt update && sudo apt install fuse
   
   # Fedora/RHEL:
   sudo dnf install fuse
   
   # Arch Linux:
   sudo pacman -S fuse2
   ```

3. **Try with explicit permissions:**
   ```bash
   ./Oxide-Linux.AppImage --no-sandbox
   ```

#### Missing dependencies
**Symptoms:** AppImage fails with "missing library" errors.

**Solutions:**
1. **Install common dependencies:**
   ```bash
   # Ubuntu/Debian:
   sudo apt install libgtk-3-0 libnss3 libasound2
   
   # Fedora/RHEL:
   sudo dnf install gtk3 nss alsa-lib
   
   # Arch Linux:
   sudo pacman -S gtk3 nss alsa-lib
   ```

2. **Check specific missing library:**
   ```bash
   ldd Oxide-Linux.AppImage | grep "not found"
   ```

#### Permission denied errors
**Symptoms:** Errors about file permissions or home directory access.

**Solutions:**
1. **Fix permissions:**
   ```bash
   chmod +x Oxide-Linux.AppImage
   sudo chown -R $USER:$USER ~/.config/oxide
   ```

2. **Check SELinux/AppArmor:**
   ```bash
   # Temporarily disable SELinux (Fedora/RHEL)
   sudo setenforce 0
   
   # Temporarily disable AppArmor (Ubuntu)
   sudo systemctl stop apparmor
   ```

---

## Performance Issues

### Slow Performance

#### High CPU Usage
**Symptoms:** Oxide uses excessive CPU, making system sluggish.

**Solutions:**
1. **Reduce AI features:**
   - Settings → AI Assistant → Disable non-essential AI features
   - Settings → Performance → Battery Profile
   
2. **Optimize tab management:**
   - Settings → Performance → Auto-suspend inactive tabs
   - Close unnecessary tabs
   - Disable tab previews

3. **Hardware acceleration:**
   - Settings → Performance → Hardware acceleration
   - Try different acceleration modes
   - Disable acceleration if problematic

#### High Memory Usage
**Symptoms:** Oxide uses excessive RAM, system runs out of memory.

**Solutions:**
1. **Enable memory optimization:**
   - Settings → Performance → Memory Management
   - Enable aggressive garbage collection
   - Set lower cache limits
   
2. **Tab management:**
   - Enable auto-suspension for inactive tabs
   - Limit maximum number of open tabs
   - Use tab grouping to organize content

3. **Background processing:**
   - Settings → Performance → Background Tasks
   - Disable non-essential AI processing
   - Reduce privacy scanning frequency

#### Slow Page Loading
**Symptoms:** Web pages load slowly or timeout frequently.

**Solutions:**
1. **Network optimization:**
   - Settings → Performance → Network
   - Enable HTTP/2 and HTTP/3
   - Configure DNS over HTTPS
   - Clear DNS cache:
     ```bash
     # Windows:
     ipconfig /flushdns
     
     # macOS:
     sudo dscacheutil -flushcache
     
     # Linux:
     sudo systemctl restart systemd-resolved
     ```

2. **Cache management:**
   - Settings → Privacy → Clear Browsing Data
   - Clear cache and cookies
   - Adjust cache size limits

### Graphics Issues

#### Rendering Problems
**Symptoms:** Pages display incorrectly, missing content, or visual artifacts.

**Solutions:**
1. **Graphics acceleration:**
   - Settings → Performance → Graphics
   - Try different rendering modes:
     - Hardware acceleration (default)
     - Software rendering
     - GPU rasterization
   
2. **Graphics driver update:**
   - Update graphics drivers
   - Try older graphics driver versions
   - Use integrated graphics instead of dedicated GPU

3. **Display settings:**
   - Check monitor refresh rate settings
   - Try different display scaling options
   - Restart Oxide after changing display settings

#### Video Playback Issues
**Symptoms:** Videos won't play, stutter, or show artifacts.

**Solutions:**
1. **Video acceleration:**
   - Settings → Performance → Video
   - Enable hardware video decoding
   - Try different video codecs
   
2. **Browser media settings:**
   - Settings → Privacy → Media
   - Enable auto-play for videos
   - Allow hardware acceleration for media

---

## AI Assistant Issues

### AI Not Responding

#### Assistant Won't Open
**Symptoms:** AI assistant panel doesn't appear when clicked.

**Solutions:**
1. **Check AI settings:**
   - Settings → AI Assistant → Enable AI Features
   - Restart Oxide after enabling
   
2. **Clear AI cache:**
   - Settings → Privacy → Clear AI Data
   - Restart Oxide
   
3. **Reset AI preferences:**
   - Settings → AI Assistant → Reset to Defaults
   - Reconfigure AI assistant

#### Slow AI Responses
**Symptoms:** AI assistant takes a long time to respond or times out.

**Solutions:**
1. **Check internet connection:**
   - AI assistant requires internet for some features
   - Test connection speed
   - Try different DNS servers
   
2. **Optimize AI settings:**
   - Settings → AI Assistant → Response Style
   - Choose "Concise" for faster responses
   - Disable voice responses if not needed
   
3. **Clear AI conversation history:**
   - AI Assistant → Clear History
   - Large conversation histories can slow responses

#### AI Gives Incorrect Information
**Symptoms:** AI assistant provides wrong or outdated information.

**Solutions:**
1. **Verify current information:**
   - Ask AI assistant to cite sources
   - Cross-check information with reliable sources
   - Use fact-checking features if available

2. **Update AI models:**
   - Settings → AI Assistant → Update AI Models
   - Check for model updates
   - Restart Oxide after updating

### AI Feature Problems

#### Content Summarization Not Working
**Symptoms:** Page summaries are empty or fail to generate.

**Solutions:**
1. **Check page compatibility:**
   - Summarization works best on text-heavy pages
   - Some complex or dynamic pages may not summarize well
   - Try refreshing the page and summarizing again

2. **Clear AI data:**
   - Settings → Privacy → Clear AI Data
   - Restart Oxide and try again

#### Smart Bookmarks Not Working
**Symptoms:** AI doesn't organize or suggest bookmarks.

**Solutions:**
1. **Enable smart bookmarking:**
   - Settings → AI Assistant → Smart Bookmarks
   - Ensure bookmarking is enabled
   
2. **Rebuild bookmark index:**
   - Settings → Privacy → Clear Bookmark Data
   - Re-import or manually create bookmarks

---

## Privacy & Security Issues

### Privacy Settings Not Working

#### Cookies Still Being Set
**Symptoms:** Third-party cookies continue to be set despite blocking.

**Solutions:**
1. **Check privacy settings:**
   - Settings → Privacy & Security → Cookies
   - Ensure "Block third-party cookies" is enabled
   - Restart Oxide after changing settings
   
2. **Site-specific overrides:**
   - Check if problematic site has cookie permissions
   - Settings → Site Settings → Cookies
   - Review and adjust per-site cookie settings

3. **Clear existing cookies:**
   - Settings → Privacy → Clear Browsing Data
   - Select "Cookies and other site data"
   - Clear and restart Oxide

#### Tracking Still Occurring
**Symptoms:** Websites still seem to track your activity.

**Solutions:**
1. **Enhanced tracking protection:**
   - Settings → Privacy & Security → Tracking Protection
   - Enable "Aggressive" protection mode
   - Enable "Block fingerprinting"
   
2. **Check tracker database:**
   - Settings → Privacy → Tracker Database
   - Update tracker database
   - Clear any cached tracker data

3. **DNS settings:**
   - Settings → Privacy → DNS over HTTPS
   - Use privacy-focused DNS servers:
     - Cloudflare: 1.1.1.1
     - Quad9: 9.9.9.9
     - NextDNS: 45.90.28.0

### Security Warnings

#### Certificate Errors
**Symptoms:** "Your connection is not secure" warnings on legitimate sites.

**Solutions:**
1. **Check system time:**
   - Ensure your system clock is accurate
   - Certificate validation depends on correct time
   
2. **Clear certificate cache:**
   - Settings → Privacy → Clear Certificate Cache
   - Restart Oxide and try again
   
3. **Update certificate store:**
   - Let Oxide update certificates automatically
   - Manual update in Settings → Privacy → Certificates

#### Sandbox Violations
**Symptoms:** Security warnings about sandbox violations.

**Solutions:**
1. **Update Oxide:**
   - Install latest version with security patches
   - Check release notes for security fixes
   
2. **Adjust sandbox settings:**
   - Settings → Privacy → Sandbox
   - Try "Standard" mode instead of "Strict"
   - Restart Oxide after changes

---

## Sync Issues

### Sync Not Working

#### Device Won't Sync
**Symptoms:** Changes made on one device don't appear on other devices.

**Solutions:**
1. **Check sync settings:**
   - Settings → Sync → Enable Sync
   - Ensure sync is enabled on all devices
   - Verify sync password is correct
   
2. **Manual sync:**
   - Settings → Sync → Sync Now
   - Check sync status for errors
   - Verify network connectivity
   
3. **Reset sync:**
   - Settings → Sync → Disconnect
   - Remove sync data from old devices
   - Reconnect with fresh sync setup

#### Sync Password Issues
**Symptoms:** Cannot remember sync password or sync fails with password error.

**Solutions:**
1. **Password recovery:**
   - Sync passwords cannot be recovered
   - You'll need to reset sync on all devices
   - Set up sync with a new password
   
2. **Sync data preservation:**
   - Sync data remains on servers
   - You'll need to re-enable sync on each device
   - Choose what to sync during setup

### Cross-Device Problems

#### Settings Not Syncing
**Symptoms:** Browser settings don't transfer between devices.

**Solutions:**
1. **Check sync options:**
   - Settings → Sync → Choose What to Sync
   - Ensure "Settings" is enabled for sync
   
2. **Device verification:**
   - Each device must be verified
   - Check verification status in sync settings
   - Re-verify devices if necessary

---

## Browser Crashes and Freezes

### Frequent Crashes

#### Oxide Crashes Frequently
**Symptoms:** Browser crashes or closes unexpectedly.

**Solutions:**
1. **Safe mode testing:**
   - Start Oxide with `--safe-mode` flag
   - If stable, the issue is with settings or data
   - Reset to defaults or selectively disable features
   
2. **Clear problematic data:**
   - Settings → Privacy → Clear Browsing Data
   - Clear cache, cookies, and site data
   - Restart Oxide and test stability
   
3. **Disable problematic features:**
   - Turn off AI features one by one
   - Disable hardware acceleration
   - Try different privacy settings

#### Specific Page Crashes
**Symptoms:** Browser crashes when visiting certain websites.

**Solutions:**
1. **Site-specific issues:**
   - Check if other browsers work on the same site
   - Report the issue with site URL
   - Add site to exception list temporarily
   
2. **Content filtering:**
   - Settings → Privacy → Content Filtering
   - Disable aggressive content filtering
   - Check for conflicting privacy extensions

### Freezes and Unresponsiveness

#### Browser Becomes Unresponsive
**Symptoms:** Oxide stops responding to user input.

**Solutions:**
1. **Force close and restart:**
   - Force quit Oxide (Ctrl+Alt+Del or Activity Monitor)
   - Restart Oxide
   - Check if issue persists
   
2. **Memory issues:**
   - Close unnecessary tabs
   - Clear memory cache
   - Restart system if memory is low
   
3. **Background processing:**
   - Settings → Performance → Background Tasks
   - Disable AI background processing
   - Reduce privacy scanning frequency

---

## Update and Compatibility Issues

### Update Problems

#### Update Fails to Install
**Symptoms:** Automatic updates fail or manual updates don't install.

**Solutions:**
1. **Manual update:**
   - Download latest version manually
   - Install over existing installation
   - Restart Oxide after update
   
2. **Update permissions:**
   - Run Oxide as administrator (Windows)
   - Check file permissions (Linux/macOS)
   - Ensure antivirus isn't blocking updates
   
3. **Clean installation:**
   - Uninstall current version
   - Clear installation directory
   - Fresh install of latest version

#### Version Compatibility Issues
**Symptoms:** Settings or data from newer version don't work after downgrade.

**Solutions:**
1. **Database migration:**
   - Let Oxide migrate data automatically
   - Check migration status in Settings → About
   - Manual database conversion if needed
   
2. **Settings reset:**
   - Reset to default settings if migration fails
   - Import settings manually if possible
   - Reconfigure important preferences

### Website Compatibility

#### Websites Don't Work Properly
**Symptoms:** Certain websites display incorrectly or don't function.

**Solutions:**
1. **Compatibility mode:**
   - Try different rendering engines
   - Settings → Advanced → Rendering Mode
   - Test with software rendering
   
2. **JavaScript and plugins:**
   - Ensure JavaScript is enabled
   - Check if site requires specific plugins
   - Allow necessary site permissions
   
3. **User agent spoofing:**
   - Settings → Advanced → User Agent
   - Try different user agent strings
   - Test with Chrome/Firefox user agent

#### Video and Audio Issues
**Symptoms:** Media content doesn't play or has poor quality.

**Solutions:**
1. **Media permissions:**
   - Settings → Privacy → Media
   - Allow camera/microphone access for sites
   - Enable auto-play for media
   
2. **Codec support:**
   - Install additional codec packages
   - Update media libraries
   - Try hardware vs software decoding

---

## Advanced Troubleshooting

### Developer Mode Troubleshooting

#### Developer Tools Not Working
**Symptoms:** F12 doesn't open developer tools or tools are blank.

**Solutions:**
1. **Enable developer tools:**
   - Settings → Advanced → Developer Tools
   - Ensure developer tools are enabled
   - Restart Oxide after enabling
   
2. **Safe mode testing:**
   - Start Oxide in safe mode
   - Test developer tools functionality
   - Identify if issue is with extensions or settings

#### Debug Information
**To collect debug information for support:**

1. **Enable debug logging:**
   - Start Oxide with `--enable-logging`
   - Reproduce the issue
   - Check log files:
     - Windows: `%APPDATA%\Oxide\logs\`
     - macOS: `~/Library/Application Support/Oxide/logs/`
     - Linux: `~/.config/oxide/logs/`

2. **Generate crash reports:**
   - Settings → About → Generate Crash Report
   - Include with support requests

3. **System information:**
   - Settings → About → System Information
   - Copy system details for support

---

## Getting More Help

### Before Contacting Support

1. **Try all solutions** in this guide
2. **Search existing issues** on GitHub
3. **Check recent updates** and release notes
4. **Test in safe mode** to isolate the problem

### What to Include in Support Requests

When reporting issues, please include:

```
Oxide Version: [Check Help → About]
Operating System: [e.g., Windows 11, macOS 13.2, Ubuntu 22.04]
Hardware: [CPU, RAM, graphics card]
Issue Description: [What happened]
Steps to Reproduce: [What you did when it happened]
Expected Behavior: [What should happen]
Actual Behavior: [What actually happened]
Error Messages: [Exact text of any error messages]
Screenshots: [If relevant to the issue]
```

### Support Channels

- **GitHub Issues**: [Report bugs and request features](https://github.com/oxide/browser/issues)
- **GitHub Discussions**: [Community support](https://github.com/oxide/browser/discussions)
- **Email Support**: support@oxide.dev
- **Documentation**: [Complete documentation](./docs/)

### Emergency Workarounds

If Oxide is completely unusable:

1. **Use another browser** temporarily
2. **Start in safe mode**: `oxide --safe-mode`
3. **Reset to defaults**: Delete configuration files
4. **Reinstall Oxide**: Fresh installation often fixes issues

---

## Prevention Tips

### Keep Oxide Running Smoothly

1. **Regular updates**: Keep Oxide updated
2. **Clear cache periodically**: Settings → Privacy → Clear Browsing Data
3. **Manage extensions**: Disable unused features
4. **Monitor performance**: Check memory and CPU usage
5. **Restart regularly**: Restart Oxide daily for optimal performance

### Avoid Common Issues

1. **Don't overload with tabs**: Keep reasonable number of open tabs
2. **Monitor storage space**: Keep sufficient free disk space
3. **Use quality hardware**: Ensure system meets minimum requirements
4. **Keep system updated**: Update operating system regularly
5. **Use antivirus wisely**: Configure antivirus to allow Oxide

---

*This troubleshooting guide is regularly updated. For the latest solutions, check our [online documentation](./docs/troubleshooting/) or contact support.*