---
outline: deep
---

# Troubleshooting

This guide helps you solve common issues with KRust.

## Connection Issues

### "Connection refused"

**Symptoms:** Cannot connect to Kafka broker.

**Possible causes:**

- Kafka broker is not running
- Wrong broker address or port
- Network connectivity issues
- Firewall blocking the connection

**Solutions:**

1. Verify the broker is running (e.g., `kafka-server-start.sh` or your container)
2. Check the broker address: `localhost:9092` or your broker's address
3. Test connectivity: `nc -zv localhost 9092`
4. Check firewall settings

### "SASL authentication failed"

**Symptoms:** Authentication errors when using `SASL_PLAINTEXT`.

**Solutions:**

1. Verify the username and password in the connection settings
2. Ensure the broker allows the PLAIN SASL mechanism
3. Check that the security type is set to `SASL_PLAINTEXT` (not `PLAINTEXT`)

### Broker requires SSL/TLS, SCRAM, or GSSAPI

KRust's connection dialog currently offers only **PLAINTEXT** and
**SASL_PLAINTEXT**. SSL/TLS and the other SASL mechanisms are compiled into the
rdkafka backend on Linux but are not yet configurable from the UI. If your broker
requires them, it cannot be connected yet — see
[Planned Features](/features#planned-features).

## UI Issues

### Application crashes on startup

**Solutions:**

1. Check that the system dependencies are installed (see
   [Installation](/installation#linux-dependencies))
2. Update graphics drivers — KRust renders with wgpu (GPU acceleration)
3. Try the other display server: Wayland vs X11
4. Run from a terminal to see error output

### UI not rendering properly

**Symptoms:** Missing icons, broken layout, blank windows.

**Solutions:**

1. Update graphics drivers
2. Check GPU acceleration support (`wgpu` needs a working Vulkan/GL backend)
3. Try Wayland vs X11
4. Check compositor settings

### Messages not displaying

**Solutions:**

1. Check the topic actually has messages
2. Verify the connection is active and the broker is reachable
3. Check the topic's fetch mode and page size in the cache settings
4. Clear the topic cache (Cache Manager, `Ctrl+M`) and fetch again

## Cache and Data Issues

### Cache takes too much disk space

Open the **Cache Manager** (`Ctrl+M`) to see per-topic disk usage and clean up
caches. Cached messages live in per-topic SQLite databases under
`~/.local/share/KRust/cache`.

### Corrupted database

**Symptoms:** Errors when loading saved data.

**Solutions:**

1. For `application.db`, KRust automatically backs up and rebuilds the database
   when a migration fails — restart the app and it should recover
2. For a per-topic message database, delete the offending
   `topic_<connection_id>_<topic>.db` file and re-fetch the topic
3. Back up `~/.local/share/KRust` before manual surgery

### Missing topics

**Solutions:**

1. Refresh the topic list from the broker
2. Verify you are on the correct connection tab — topics belong to a connection
3. Check the live search filter is not hiding the topic

## Performance Issues

### Slow message loading

**Solutions:**

1. Reduce the page size in the topic's cache settings
2. Read from the local cache instead of fetching live
3. Check network bandwidth and broker performance
4. Increase the worker thread count in Settings (`Ctrl+E`)

### High memory usage

**Solutions:**

1. Close unneeded connection tabs
2. Clear message caches (Cache Manager, `Ctrl+M`)
3. Restart the application

## Data Locations and Inspection

All data lives in `~/.local/share/KRust`:

```bash
# Application database: connections, topics, cache settings
sqlite3 ~/.local/share/KRust/application.db ".tables"
# kr_connection  kr_topic  kr_topic_cache

# Inspect connections
sqlite3 ~/.local/share/KRust/application.db \
  "SELECT id, name, brokersList, securityType FROM kr_connection;"

# Per-topic cached messages (cache directory)
sqlite3 ~/.local/share/KRust/cache/topic_1_my-topic.db \
  "SELECT partition, offset, key FROM kr_message LIMIT 10;"
```

Settings are in `~/.local/share/KRust/settings.json`; window geometry in
`state.json`.

## Debug Logging

KRust uses `tracing` with an env-filter: set `RUST_LOG` to control verbosity.
Logs go to stderr, so run KRust from a terminal to see them:

```bash
# Everything
RUST_LOG=debug krust

# Just KRust's own code
RUST_LOG=krust=debug krust
```

On Windows (PowerShell):

```powershell
$env:RUST_LOG = "debug"
.\krust.exe
```

## Platform-Specific Notes

### Linux

- **Wayland/X11 issues**: try the other display server; update graphics drivers
- **File pickers**: KRust uses xdg-desktop-portal on Linux; a portal backend
  (e.g., xdg-desktop-portal-gtk or -kde) must be installed

### Windows

- **Installer**: use the Inno Setup installer from the Nightly release
- **Antivirus blocking**: add KRust to your exclusions if the binary is flagged

### macOS

KRust is not packaged for macOS yet; builds are planned for a future release.

## Getting Help

If you cannot resolve an issue:

1. **Check existing issues**: [GitHub Issues](https://github.com/miguelbaldi/krust/issues)
2. **Search this documentation** for similar problems
3. **Enable debug logging** and collect the output for analysis
4. **Report the issue** with detailed error information, your OS, and KRust version

## Common Error Messages

| Error                    | Meaning               | Solution                          |
| ------------------------ | --------------------- | --------------------------------- |
| "Connection refused"     | Broker not reachable  | Check broker status and address   |
| "SASL authentication failed" | Bad credentials   | Check username/password           |
| Database error           | Corrupted data        | Restart (auto-recovery) or reset  |
| "Topic not found"        | Topic doesn't exist   | Verify the name; refresh topics   |
| Delivery timeout on send | Broker unreachable    | Check connectivity; see logs      |

## Maintenance

### Regular Maintenance

1. Clear caches periodically (Cache Manager, `Ctrl+M`)
2. Update to the latest nightly (re-download or rebuild)
3. Review settings

### Backup

Back up everything by copying the application data directory:

```bash
cp -r ~/.local/share/KRust ~/krust-backup
```

### Updates

```bash
# Nightly: re-download from the release page, or update a source build
cd krust
git pull
cargo build --release
```

::: tip
Keep a backup of `~/.local/share/KRust` before major version jumps or database
surgery.
:::
