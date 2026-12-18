---
outline: deep
---

# Features

This page covers all the features available in KRust.

## Overview

KRust provides a comprehensive set of features for managing Apache Kafka clusters. From basic topic management to advanced monitoring and configuration, KRust has everything you need.

## Connection Management

### Adding Connections

KRust allows you to manage multiple Kafka cluster connections:

1. Click "Add Connection" from the menu
2. Enter the broker address (e.g., `localhost:9092`)
3. Configure authentication if required
4. Save the connection

### Connection Settings

Each connection can have:

- **Broker Address**: Kafka broker host and port
- **SSL Configuration**: Enable/disable SSL/TLS
- **Authentication**: SASL authentication settings
- **Security Protocol**: PLAIN, SCRAM, GSSAPI, etc.

### Multiple Connections

You can switch between multiple connections:

- Each connection is saved separately
- Switch using the connection selector
- No data is shared between connections

## Topic Management

### Creating Topics

Create new topics with customizable settings:

- **Topic Name**: Unique identifier
- **Number of Partitions**: How many partitions (default: 1)
- **Replication Factor**: Number of replicas
- **Default Partition Size**: Size of each partition
- **Retention**: Message retention settings

```rust
// Example topic creation
let topic = Topic {
    name: "my-topic".to_string(),
    num_partitions: 3,
    replication_factor: 1,
    config: HashMap::new(),
};
```

### Topic Details

View detailed information about topics:

- **Partitions**: Number and status of partitions
- **Replicas**: Current replica assignments
- **Leader**: Current leader for each partition
- **Under Replicas**: Replicas that are not in sync
- **Configuration**: Topic-level settings

### Deleting Topics

Delete topics when no longer needed:

1. Select the topic
2. Click "Delete Topic"
3. Confirm deletion

### Topic Configuration

Modify topic settings:

- Change number of partitions
- Adjust retention policies
- Update replication settings
- Modify compression settings

## Message Management

### Viewing Messages

Browse messages in topics:

- **Message List**: See all messages
- **Message Details**: View individual message properties
- **Search**: Find specific messages
- **Filter**: Filter by key, value, timestamp

### Message Properties

Each message includes:

- **Offset**: Position in the partition
- **Timestamp**: When the message was produced
- **Key**: Message key (if present)
- **Value**: Message payload
- **Headers**: Message headers
- **Partition**: Partition ID

### Message Production

Send messages to topics:

1. Select a topic
2. Click "Send Message"
3. Enter the message content
4. Optionally add a key
5. Click "Send"

### Message Batching

Send multiple messages at once:

- Use the batch send feature
- Enter multiple messages
- Send as a batch

## Consumer Groups

### Consumer Group Overview

Monitor consumer groups:

- **Group ID**: Unique identifier
- **Members**: Current consumers in the group
- **State**: Active, rebalancing, etc.
- **Lag**: Unconsumed messages

### Consumer Details

View detailed consumer information:

- **Assigned Partitions**: Partitions handled by each consumer
- **Offset**: Current consumption position
- **Lag**: Behind the latest offset
- **Heartbeat**: Last activity time

### Managing Consumers

- View consumer assignments
- Monitor consumer health
- Check rebalance events

## Cluster Information

### Broker Information

View details about Kafka brokers:

- **Broker ID**: Unique broker identifier
- **Host**: Broker hostname
- **Port**: Broker port
- **Rack**: Broker rack (if configured)

### Cluster Metadata

Get cluster-wide information:

- **Total Brokers**: Number of brokers
- **Topics**: Number of topics
- **Partitions**: Total partitions
- **Consumer Groups**: Number of groups

### Cluster Health

Monitor cluster status:

- **Under Replicas**: Replicas that are not in sync
- **Offline Partitions**: Partitions with no leader
- **Controller**: Current controller broker

## Message Viewer

### Text Box

The message viewer provides:

- **Syntax Highlighting**: Color-coded message content
- **Line Numbers**: For easy navigation
- **Search**: Find text within messages
- **Copy**: Copy message content

### Features

- Multi-line editing
- Rich text formatting
- Real-time validation
- Error highlighting

## Task Management

### Background Tasks

Monitor background operations:

- **Task List**: All running tasks
- **Status**: Progress and completion
- **Logs**: Task execution logs

### Task Types

- Message production
- Topic creation
- Consumer group operations
- Configuration changes

## Settings

### Connection Settings

Configure connection parameters:

- Broker address
- SSL settings
- Authentication
- Security protocol

### Application Settings

Customize KRust behavior:

- **Language**: Interface language
- **Theme**: Light/dark mode
- **Font**: Font family and size
- **Window Size**: Default window dimensions

### Preferences

Save your preferences:

- Connection defaults
- UI settings
- Keyboard shortcuts
- Message display options

## Keyboard Shortcuts

KRust includes comprehensive keyboard shortcuts:

| Shortcut | Action |
|----------|--------|
| `Ctrl+N` | New message |
| `Ctrl+S` | Send message |
| `Ctrl+F` | Search messages |
| `Ctrl+D` | Delete topic |
| `Ctrl+T` | Create topic |
| `Ctrl+I` | Show information |
| `Ctrl+P` | Show preferences |
| `Ctrl+R` | Refresh |
| `Ctrl+Z` | Undo |
| `Ctrl+Y` | Redo |
| `Ctrl+V` | Paste |
| `Ctrl+C` | Copy |
| `Ctrl+X` | Cut |

## Performance

### Optimizations

- **Asynchronous I/O**: Non-blocking Kafka operations
- **Connection Pooling**: Efficient connection management
- **Caching**: Local data caching for faster access
- **Batch Operations**: Efficient bulk operations

### Resource Usage

- **Memory**: Optimized for large clusters
- **CPU**: Efficient background processing
- **Network**: Minimal overhead

## Security

### Authentication

- **SASL**: Support for various SASL mechanisms
- **SSL/TLS**: Encrypted connections
- **GSSAPI**: Kerberos authentication

### Data Protection

- **Local Storage**: Encrypted local cache
- **Connection Security**: TLS/SSL for brokers
- **User Credentials**: Secure credential storage

## Internationalization

### Multi-Language Support

KRust supports multiple languages:

- English
- Portuguese
- Spanish
- French
- German
- And more...

### Language Switching

- Change language in Settings
- System language detection
- Manual language selection

## Platform Support

### Linux

- Full libcosmic integration
- Native file dialogs
- GPU acceleration
- Wayland support

### Windows

- Native dialogs
- Full functionality
- Modern UI

### macOS

- Planned for future releases
- Native integration

## API Integration

### Rust API

The underlying Rust API provides:

- **Repository**: Data access layer
- **Kafka**: Kafka protocol implementation
- **UI**: User interface components
- **Worker**: Background task management

### Integration Examples

```rust
// List all connections
let connections = repository.list_all_connections().unwrap();

// Get broker information
let brokers = repository.list_all_brokers().unwrap();

// Create a topic
repository.create_topic(&topic_config).unwrap();

// List messages
let messages = repository.list_messages(&topic_name).unwrap();
```

## Future Features

Planned features for future releases:

- [ ] Advanced topic configuration
- [ ] ACL management
- [ ] Schema Registry integration
- [ ] MirrorMaker support
- [ ] Connect plugins
- [ ] Real-time notifications
- [ ] Dashboard analytics

## Conclusion

KRust provides a comprehensive set of features for managing Kafka clusters. Whether you're a developer, operations engineer, or data engineer, KRust has the tools you need to work efficiently with Kafka.

For more information, see:

- [Installation](./installation)
- [Getting Started](./getting-started)
- [API Documentation](./api-documentation)
