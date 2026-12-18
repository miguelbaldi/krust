---
outline: deep
---

# Troubleshooting

This guide helps you solve common issues with KRust.

## Connection Issues

### "Connection refused"

**Symptoms:** Cannot connect to Kafka broker.

**Possible Causes:**
- Kafka broker is not running
- Wrong broker address or port
- Network connectivity issues
- Firewall blocking connection

**Solutions:**
1. Verify Kafka is running: `kafka-server-start.sh`
2. Check broker address: `localhost:9092` or your broker's address
3. Test connectivity: `telnet localhost 9092`
4. Check firewall settings
5. Verify network configuration

### "SSL certificate verification failed"

**Symptoms:** SSL/TLS connection errors.

**Solutions:**
1. Enable "SSL" in connection settings
2. Add CA certificates to trust store
3. Use "Disable SSL verification" if self-signed certificates
4. Check certificate validity dates

### "SASL authentication failed"

**Symptoms:** Authentication errors with SASL.

**Solutions:**
1. Verify SASL mechanism (PLAIN, SCRAM, etc.)
2. Check username and password
3. Ensure broker supports the SASL mechanism
4. Verify network connectivity to broker

## UI Issues

### "Application crashes on startup"

**Symptoms:** KRust crashes when launching.

**Solutions:**
1. Check for missing dependencies
2. Update to latest version
3. Rebuild from source if binary
4. Check system logs for errors

### "UI not rendering properly"

**Symptoms:** Missing icons, broken layout, etc.

**Solutions:**
1. Verify libcosmic installation
2. Check GPU acceleration settings
3. Update graphics drivers
4. Try with Wayland vs X11

### "Messages not displaying"

**Symptoms:** Empty message view or errors.

**Solutions:**
1. Check topic has messages
2. Verify connection is active
3. Clear topic cache
4. Check message retention settings

## Performance Issues

### "Slow message loading"

**Symptoms:** Long delays when loading messages.

**Solutions:**
1. Reduce page size in settings
2. Clear local cache
3. Check network bandwidth
4. Verify broker performance

### "High memory usage"

**Symptoms:** KRust uses excessive memory.

**Solutions:**
1. Close unnecessary connections
2. Clear message cache
3. Restart application
4. Check system memory

## Data Issues

### "Corrupted database"

**Symptoms:** Errors when loading saved data.

**Solutions:**
1. Backup current data
2. Reset database via Settings
3. Reconnect to topics
4. Clear application data

### "Missing topics"

**Symptoms:** Topics not showing after connection.

**Solutions:**
1. Refresh connection
2. Reconnect to broker
3. Clear topic cache
4. Verify topic exists on broker

## Platform-Specific Issues

### Linux

#### "Wayland compatibility issues"

**Solutions:**
1. Try X11 instead of Wayland
2. Update libcosmic
3. Check compositor settings

#### "Flatpak permission errors"

**Solutions:**
1. Grant file system permissions
2. Update Flatpak runtime
3. Reinstall Flatpak package

### Windows

#### "Visual Studio dependency errors"

**Solutions:**
1. Install Visual Studio with C++ workload
2. Update Windows SDK
3. Rebuild from source

#### "Antivirus blocking"

**Solutions:**
1. Add KRust to exclusions
2. Check Windows Defender settings
3. Verify digital signature

### macOS

#### "App not opening"

**Solutions:**
1. Quit and relaunch
2. Check Gatekeeper settings
3. Reinstall application
4. Update to latest version

## Configuration Issues

### "Settings not saving"

**Symptoms:** Settings reset after restart.

**Solutions:**
1. Verify cache directory permissions
2. Check disk space
3. Reset settings
4. Check file system integrity

### "Language not changing"

**Symptoms:** UI remains in original language.

**Solutions:**
1. Restart application
2. Clear language cache
3. Verify system language
4. Reset settings

## Debugging Tips

### Enable Verbose Logging

```bash
# Linux
KRUST_LOG=debug krust

# Windows
set KRUST_LOG=debug
krust.exe

# macOS
KRUST_LOG=debug krust
```

### Check Logs

```bash
# Find log files
find ~/.config/krust -name "*.log"

# Check application logs
journalctl -u krust  # Systemd
```

### Test Connection

```bash
# Test Kafka connectivity
kafka-topics --bootstrap-server localhost:9092 --describe

# Test broker health
nc -zv localhost 9092
```

### Database Inspection

```bash
# Check database
sqlite3 ~/.config/krust/connections.db ".schema"

# View data
sqlite3 ~/.config/krust/connections.db "SELECT * FROM connections;"
```

## Getting Help

If you cannot resolve an issue:

1. **Check existing issues**: [GitHub Issues](https://github.com/miguelbaldi/krust/issues)
2. **Search documentation**: Look for similar problems
3. **Enable debug logging**: Collect logs for analysis
4. **Report the issue**: Provide detailed error information
5. **Join community**: Ask for help in community channels

## Common Error Messages

| Error | Meaning | Solution |
|-------|---------|----------|
| "Connection refused" | Broker not reachable | Check broker status |
| "SSL handshake failed" | SSL/TLS issue | Verify certificates |
| "SASL authentication failed" | Auth credentials | Check username/password |
| "Database error" | Data corruption | Reset database |
| "Topic not found" | Topic doesn't exist | Verify topic name |
| "Partition not found" | Partition issue | Check partition count |
| "Message not found" | No messages | Check retention |

## Maintenance

### Regular Maintenance

1. **Clear cache periodically**
2. **Update to latest version**
3. **Review settings**
4. **Backup important data**

### Database Maintenance

```bash
# Backup database
cp ~/.config/krust/connections.db ~/krust-backup.db

# Clear all caches
rm -rf ~/.config/krust/*
```

### Application Updates

```bash
# Check for updates
krust --version

# Update from releases
# Download latest release and replace

# Update via package manager
sudo apt-get update
sudo apt-get upgrade krust
```

## Prevention

- Keep KRust updated
- Regularly clear cache
- Use stable Kafka versions
- Backup important data
- Test configurations before use

---

<div class="tip">
**Tip:** Enable debug logging when reporting issues to help developers diagnose problems faster.
</div>
