---
outline: deep
---

# Getting Started with KRust

Welcome to KRust! This guide will help you understand the basics of KRust and get you started with managing Kafka clusters.

## What is KRust?

KRust is a modern, cross-platform Kafka client built with Rust and libcosmic. It provides a comprehensive set of tools for working with Apache Kafka, including:

- Topic management
- Message viewing and production
- Consumer group monitoring
- Cluster information
- Settings configuration

## Prerequisites

Before using KRust, ensure you have:

- **A running Kafka cluster** - You can use a local installation or connect to a remote cluster
- **Basic understanding of Kafka concepts** - Topics, partitions, producers, consumers
- **At least one Kafka broker** available for connection

## Installation

See the [Installation](./installation) guide for detailed installation instructions for your platform.

## First Steps

### 1. Launch KRust

Once installed, you can launch KRust in one of these ways:

- **Linux**: Click the KRust icon in your application menu or run `krust` from terminal
- **Windows**: Launch from Start menu or run `krust.exe`

### 2. Connect to a Kafka Cluster

When you first open KRust, you'll be prompted to connect to a Kafka cluster:

1. Click "Add Connection" or use the connection dialog
2. Enter your Kafka broker address (e.g., `localhost:9092`)
3. Provide authentication details if required
4. Click "Connect"

### 3. Explore Your Topics

Once connected, you can:

- View all topics in your cluster
- See topic details (partitions, replication factor, etc.)
- Browse messages in each topic
- Create new topics or delete existing ones

### 4. Send Messages

To send messages to a topic:

1. Select a topic
2. Click "Send Message"
3. Compose your message in the text box
4. Click "Send"

### 5. View Messages

To view messages:

1. Select a topic
2. Click "View Messages"
3. Browse through the message history
4. Use the search feature to find specific messages

## Common Tasks

### Creating a Topic

```rust
// Example: Creating a topic with 3 partitions
let topic_config = TopicConfig {
    name: "my-topic".to_string(),
    num_partitions: 3,
    replication_factor: 1,
    // ... other settings
};
```

### Viewing Cluster Information

```rust
// Example: Getting broker information
let brokers = repository.list_all_brokers().unwrap();
for broker in brokers {
    println!("Broker {}: {}", broker.id, broker.host);
}
```

### Managing Consumer Groups

```rust
// Example: Listing consumer groups
let groups = repository.list_all_consumer_groups().unwrap();
for group in groups {
    println!("Group: {}", group.group_id);
}
```

## Keyboard Shortcuts

KRust includes several keyboard shortcuts for efficient navigation:

| Shortcut | Action |
|----------|--------|
| `Ctrl+N` | New message |
| `Ctrl+S` | Send message |
| `Ctrl+F` | Search messages |
| `Ctrl+D` | Delete topic |
| `Ctrl+T` | Create topic |
| `Ctrl+I` | Show information |
| `Ctrl+P` | Show preferences |

## Tips for New Users

1. **Start with a test cluster** - Use a local Kafka installation for learning
2. **Explore the UI** - Click through different sections to understand the interface
3. **Read the documentation** - Each section has detailed information
4. **Check the settings** - Configure your preferences for a better experience
5. **Use the help menu** - Access additional resources and documentation

## Next Steps

Once you're comfortable with the basics:

- [Read about Features](./features) - Learn about all capabilities
- [Check Installation](./installation) - Install on your platform
- [Explore API](./api-documentation) - Understand the underlying Rust API

## Support

If you encounter issues or have questions:

- Check the [Issues](https://github.com/miguelbaldi/krust/issues) on GitHub
- Review the [Contributing](./contributing) guide
- Join the community discussions

---

<div class="tip">
**Pro Tip:** KRust supports multiple connections simultaneously. You can switch between different Kafka clusters easily using the connection selector.
</div>
