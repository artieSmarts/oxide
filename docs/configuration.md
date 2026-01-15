# Oxide Configuration Guide

This guide explains how to configure Oxide for optimal performance, privacy, and user experience using the built-in configuration profiles and customization options.

## Table of Contents

- [Configuration Overview](#configuration-overview)
- [Default Settings](#default-settings)
- [Privacy Profiles](#privacy-profiles)
- [Performance Profiles](#performance-profiles)
- [Custom Configuration](#custom-configuration)
- [Advanced Configuration](#advanced-configuration)
- [Configuration Best Practices](#configuration-best-practices)

---

## Configuration Overview

Oxide provides multiple ways to configure your browser experience:

### 1. **Built-in Profiles**
- **Privacy Profiles**: Pre-configured privacy and security settings
- **Performance Profiles**: Optimized settings for different hardware and use cases
- **Auto-Detect**: Automatic optimization based on your system

### 2. **Interactive Configuration**
- **Settings Interface**: User-friendly configuration through the browser UI
- **First-Run Setup Wizard**: Guided configuration during initial setup
- **Profile Switching**: Easy switching between predefined profiles

### 3. **Advanced Configuration**
- **Manual Settings**: Fine-grained control over individual settings
- **Configuration Files**: Direct editing of configuration files
- **Command Line Options**: Runtime configuration via command line

---

## Default Settings

Oxide comes with carefully balanced default settings designed to provide a good out-of-the-box experience for most users.

### General Settings

```toml
[general]
startup_mode = "restore_session"  # Restore your previous tabs
homepage = "https://start.oxide.dev"
new_tab_page = "https://start.oxide.dev"
language = "en-US"
```

**What this means:**
- Oxide will restore your previous browsing session when you start the browser
- Your homepage is set to Oxide's clean, privacy-focused start page
- New tabs open to the same start page for consistency
- Interface language is automatically detected from your system

### Privacy Defaults

```toml
[privacy]
enable_tracking_protection = true
tracking_protection_level = "standard"
block_third_party_cookies = true
enable_fingerprinting_protection = true
enable_dnt = true
```

**Privacy Protection Level: Standard**
- ✅ Blocks known trackers
- ✅ Blocks third-party cookies
- ✅ Protects against fingerprinting
- ✅ Sends Do Not Track signals
- ✅ Allows essential website functionality

### Performance Defaults

```toml
[performance]
hardware_acceleration = true
cache_size_mb = 500
enable_parallel_downloads = true
max_parallel_downloads = 6
```

**Balanced Performance:**
- ✅ Uses your GPU for faster rendering
- ✅ Caches web content for faster loading
- ✅ Downloads multiple files simultaneously
- ✅ Optimizes for typical consumer hardware

---

## Privacy Profiles

Choose the privacy profile that best matches your needs:

### 🛡️ Standard Privacy (Recommended)

**Best for:** Most users who want good privacy protection without sacrificing functionality

**Key Features:**
- Blocks third-party cookies and known trackers
- Protects against fingerprinting
- Allows necessary website functionality
- Syncs bookmarks and settings across devices
- AI features enabled with privacy protections

**Use Cases:**
- General web browsing
- Online shopping and banking
- Social media use
- Work and productivity

### 🔒 Enhanced Privacy

**Best for:** Users who want maximum privacy protection with minimal data collection

**Key Features:**
- Blocks all third-party cookies
- Aggressive tracking protection
- No background AI processing
- Limited media permissions
- No sync to protect privacy

**Use Cases:**
- Sensitive research and browsing
- Avoiding personalized ads
- Maximum privacy protection
- Public Wi-Fi browsing

### 🛠️ Maximum Security

**Best for:** Activities requiring complete privacy isolation

**Key Features:**
- Complete data isolation
- Default private browsing mode
- No AI features (disabled completely)
- Blocked all media permissions
- No data synchronization

**Use Cases:**
- Whistleblowing and sensitive communications
- Bypassing censorship
- Anonymous research
- High-risk browsing activities

### 💼 Work/Professional

**Best for:** Professional environments where convenience meets security

**Key Features:**
- Balanced privacy protection
- Full sync capabilities for convenience
- AI features enabled for productivity
- Standard security measures
- Cloudflare DNS for reliability

**Use Cases:**
- Corporate environments
- Freelance work
- Team collaboration
- Professional development

### 👨‍👩‍👧‍👦 Family Safe

**Best for:** Family environments with children

**Key Features:**
- Enhanced tracking protection
- Restricted camera/microphone access
- AI content filtering for safety
- Family-friendly DNS servers
- Privacy-conscious sync settings

**Use Cases:**
- Family computers
- Educational browsing
- Children's safety
- Shared devices

---

## Performance Profiles

Optimize Oxide for your specific hardware and use case:

### 🤖 Auto-Detect (Recommended)

**Automatically configures Oxide based on:**
- CPU cores and architecture
- RAM amount
- GPU capabilities
- Power source (battery/ac)
- Storage type (SSD/HDD)

**Best for:** Users who want optimal performance without manual configuration

### ⚡ Performance

**System Requirements:**
- 16GB+ RAM
- 4+ CPU cores
- Dedicated GPU recommended

**Optimized for:**
- Gaming and entertainment
- Video editing and creation
- Power users and developers
- High-end workstations

**Key Features:**
- Maximum hardware acceleration
- Large cache for content
- All AI features enabled
- High parallel download limits
- Aggressive memory pre-allocation

### ⚖️ Balanced (Default)

**System Requirements:**
- 8GB+ RAM
- 2+ CPU cores

**Optimized for:**
- General web browsing
- Office work and productivity
- Streaming and media consumption
- Typical consumer use

**Key Features:**
- Moderate resource usage
- Hardware acceleration when available
- Smart AI processing
- Reasonable cache size
- Balanced memory management

### 🔋 Battery

**System Requirements:**
- 4GB+ RAM
- 2+ CPU cores
- Laptop or mobile device

**Optimized for:**
- Extending battery life
- Mobile and travel use
- Power conservation
- Long browsing sessions

**Key Features:**
- Disabled GPU acceleration
- Reduced network activity
- Aggressive memory management
- Minimal AI processing
- Quick tab freezing

### 🖥️ Low-End Hardware

**System Requirements:**
- 4-8GB RAM
- 2+ CPU cores
- Basic integrated graphics

**Optimized for:**
- Older computers
- Basic web browsing
- Minimal resource usage
- Compatibility focus

**Key Features:**
- No hardware acceleration
- Small cache size
- Text-only AI features
- Aggressive memory management
- Basic functionality focus

### 🎮 Gaming

**System Requirements:**
- 16GB+ RAM
- 4+ CPU cores
- Dedicated GPU
- NVMe SSD recommended

**Optimized for:**
- Online gaming
- Game downloads and updates
- Streaming and esports
- Multimedia content

**Key Features:**
- Maximum bandwidth usage
- Large cache for game content
- No tab freezing for gaming tabs
- Full AI integration
- Gaming-optimized privacy settings

### 💻 Developer

**System Requirements:**
- 8GB+ RAM
- 2+ CPU cores

**Optimized for:**
- Web development
- Testing and debugging
- Technical work
- Development environments

**Key Features:**
- Developer tools enabled
- Debug logging active
- Experimental features available
- No privacy restrictions for testing
- Optimized for development workflows

### 🖥️ Server/Headless

**System Requirements:**
- 2GB+ RAM
- 1+ CPU cores
- Headless environment

**Optimized for:**
- Server environments
- Automated testing
- Headless browsing
- Minimal resource usage

**Key Features:**
- No GPU acceleration
- Minimal memory usage
- No AI features
- Quick tab freezing
- Server-optimized privacy settings

---

## Custom Configuration

### Creating Custom Profiles

You can create your own custom profiles by combining settings from existing profiles:

1. **Start with a Base Profile**
   - Choose the closest profile to your needs
   - Use it as your starting point

2. **Modify Individual Settings**
   - Go to Settings → Advanced → Custom Configuration
   - Adjust specific settings to match your preferences

3. **Test and Iterate**
   - Test the configuration with your typical workflows
   - Fine-tune settings based on performance and needs

### Common Customization Scenarios

#### Gaming Setup with Privacy
```toml
# Based on Gaming profile with Enhanced Privacy
[privacy]
tracking_protection_level = "strict"
block_third_party_cookies = true

[performance]
cache_size_mb = 2048
max_parallel_downloads = 16
tab_freezing_enabled = false
```

#### Development with Maximum Features
```toml
# Based on Developer profile with Performance features
[performance]
hardware_acceleration = true
cache_size_mb = 1024
ai_processing_threads = 4

[advanced]
enable_experimental_features = true
log_level = "debug"
```

#### Family Computer with Limited AI
```toml
# Based on Family profile with reduced AI
[ai_assistant]
ai_enabled = true
ai_learning_enabled = false
ai_proactive_suggestions = false
ai_background_processing = false
```

---

## Advanced Configuration

### Command Line Configuration

Override settings when launching Oxide:

```bash
# Privacy-focused launch
oxide --privacy-profile=enhanced --block-cookies --block-trackers

# Performance-focused launch
oxide --performance-profile=performance --enable-acceleration --large-cache

# Developer launch
oxide --profile=developer --enable-logging --enable-dev-tools --experimental-features

# Battery optimization
oxide --profile=battery --disable-gpu --minimal-cache

# Custom flags
oxide --custom-flag="--enable-features=WebRTC"
oxide --custom-flag="--disable-background-timer-throttling"
```

### Configuration File Location

**Manual configuration files are stored at:**

- **Windows**: `%APPDATA%\Oxide\config\`
- **macOS**: `~/Library/Application Support/Oxide/config/`
- **Linux**: `~/.config/oxide/config/`

**Key files:**
- `settings.toml` - User settings and preferences
- `profiles.toml` - Custom profiles (user-created)
- `performance.toml` - Performance configuration
- `privacy.toml` - Privacy settings

### Environment Variables

Some settings can be controlled via environment variables:

```bash
# Force privacy profile
export OXIDE_PRIVACY_PROFILE=enhanced

# Performance tuning
export OXIDE_CACHE_SIZE=1024
export OXIDE_MAX_CONNECTIONS=12

# Development settings
export OXIDE_LOG_LEVEL=debug
export OXIDE_ENABLE_DEVTOOLS=true

# Battery optimization
export OXIDE_BATTERY_MODE=true
export OXIDE_DISABLE_GPU=true
```

---

## Configuration Best Practices

### For New Users

1. **Start with Auto-Detect**
   - Let Oxide automatically configure for your system
   - Experience the browser for a few days
   - Then consider manual optimization

2. **Choose Appropriate Profiles**
   - **Gaming/Video**: Performance profile
   - **General Use**: Balanced profile
   - **Laptop**: Battery profile
   - **Privacy-Conscious**: Enhanced Privacy profile

3. **Test Before Committing**
   - Try different profiles for a day each
   - Notice performance and functionality differences
   - Choose the profile that works best for you

### For Power Users

1. **Create Hybrid Profiles**
   - Combine privacy settings from one profile
   - Mix performance settings from another
   - Customize AI features based on needs

2. **Monitor Performance**
   - Use Oxide's built-in performance monitor
   - Check memory usage with different configurations
   - Adjust settings based on actual usage patterns

3. **Version Control Your Configuration**
   - Keep backups of your configuration files
   - Document changes you make
   - Test configurations before applying to production

### For Different Use Cases

#### High-Security Environments
```toml
# Maximum security configuration
[privacy]
tracking_protection_level = "strict"
block_all_cookies = true
clear_data_on_exit = true
private_browsing_default = true

[ai_assistant]
ai_enabled = false

[sync]
sync_enabled = false
```

#### Development and Testing
```toml
# Developer-friendly configuration
[performance]
enable_logging = true
log_level = "debug"
enable_experimental_features = true
developer_tools_enabled = true

[privacy]
tracking_protection_level = "custom"
block_third_party_cookies = false
```

#### Gaming and Entertainment
```toml
# Gaming-optimized configuration
[performance]
cache_size_mb = 2048
max_parallel_downloads = 16
tab_freezing_enabled = false
hardware_acceleration = true

[privacy]
block_third_party_cookies = false  # Some games need cookies
```

### Performance Optimization Tips

1. **Memory Management**
   - Enable tab freezing for better memory usage
   - Use appropriate cache sizes for your RAM amount
   - Monitor memory usage and adjust settings

2. **CPU Optimization**
   - Match AI processing threads to your CPU cores
   - Disable unnecessary background processing
   - Use hardware acceleration when available

3. **Network Optimization**
   - Adjust parallel downloads based on your connection
   - Enable predictive loading for faster browsing
   - Use appropriate DNS servers for your region

4. **Storage Optimization**
   - Use SSD cache for better performance
   - Clear cache regularly to free space
   - Monitor disk usage and adjust cache sizes

### Privacy Optimization Tips

1. **Tracking Protection**
   - Start with Standard protection and increase if needed
   - Use Enhanced for maximum privacy
   - Test websites after changing settings

2. **Cookie Management**
   - Block third-party cookies for better privacy
   - Allow first-party cookies for site functionality
   - Use Maximum Security for complete cookie blocking

3. **Data Synchronization**
   - Enable sync for convenience (encrypted)
   - Disable sync for maximum privacy
   - Choose what data to sync carefully

4. **AI and Learning**
   - Enable AI features for better experience
   - Disable learning to protect privacy
   - Use local AI processing when available

---

## Troubleshooting Configuration Issues

### Profile Not Applying

**Symptoms:** Changed settings don't seem to take effect

**Solutions:**
1. **Restart Oxide** after changing profiles
2. **Check profile compatibility** with your hardware
3. **Clear configuration cache** if problems persist
4. **Reset to defaults** and reconfigure

### Poor Performance

**Symptoms:** Browser feels slow or unresponsive

**Solutions:**
1. **Switch to Battery profile** temporarily
2. **Reduce cache size** if running low on storage
3. **Disable hardware acceleration** if causing issues
4. **Check for background AI processing** overload

### Privacy Settings Not Working

**Symptoms:** Still seeing ads or being tracked

**Solutions:**
1. **Verify profile settings** are applied correctly
2. **Check for site-specific exceptions**
3. **Clear cookies and data** after changing settings
4. **Update tracker database** in privacy settings

### Configuration File Corruption

**Symptoms:** Settings keep resetting or Oxide won't start

**Solutions:**
1. **Restore from backup** configuration files
2. **Delete corrupted files** and restart Oxide
3. **Reset to default settings** and reconfigure
4. **Check file permissions** on configuration directory

---

## Getting Help with Configuration

### Self-Help Resources

1. **Configuration Guide** (this document)
2. **User Guide** for general browser usage
3. **Troubleshooting Guide** for common issues
4. **Performance Guide** for optimization tips

### Community Support

1. **GitHub Discussions**: Configuration tips and help
2. **User Forums**: Share custom configurations
3. **Discord Community**: Real-time help and discussion

### Professional Support

1. **Email Support**: support@oxide.dev
2. **Documentation Issues**: Report via GitHub Issues
3. **Feature Requests**: Suggest new configuration options

---

*Configuration is a personal preference. Experiment with different settings to find what works best for your needs and hardware.*