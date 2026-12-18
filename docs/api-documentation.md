---
outline: deep
---

# API Documentation

This page documents the Rust API used by KRust for Kafka operations.

## Repository Module

The `MessagesRepository` is the core data access layer for KRust.

### MessagesRepository

#### Core Methods

```rust
// Initialize the repository
pub fn new(connection_id: isize, topic_name: &String) -> Self

// Get database connection
pub fn get_connection(&self) -> Connection

// Initialize database
pub fn init(&mut self) -> Result<(), ExternalError>

// Save a message to the database
pub fn save_message(
    &mut self,
    partition: i32,
    offset: i64,
    key: Option<String>,
    value: String,
    timestamp: Option<i64>,
    headers: Vec<KrustHeader>,
) -> Result<(), ExternalError>

// Count messages in a topic
pub fn count_messages(&mut self) -> Result<i64, ExternalError>

// Find partition offsets
pub fn find_offsets(&mut self) -> Result<Vec<Partition>, ExternalError>

// Find messages (paged)
pub fn find_messages_paged(
    &mut self,
    page: u16,
    page_size: u16,
    fetch_mode: FetchMode,
) -> Result<Vec<KrustMessage>, ExternalError>
```

### Connection Management

```rust
// MessagesRepository (connection-level)
pub fn connection_by_id(&mut self, id: isize) -> Option<KrustConnection>
pub fn list_all_connections(&mut self) -> Result<Vec<KrustConnection>, ExternalError>
pub fn save_connection(
    &mut self,
    id: isize,
    name: String,
    brokers_list: String,
    security_type: KrustConnectionSecurityType,
    sasl_mechanism: Option<String>,
    sasl_username: Option<String>,
    sasl_password: Option<String>,
    color: Option<String>,
    timeout: Option<isize>,
) -> Result<(), ExternalError>
pub fn delete_connection(&mut self, conn_id: isize) -> Result<usize, ExternalError>

// Topic management
pub fn save_topic(
    &mut self,
    connection_id: isize,
    topic_name: String,
    partitions: Vec<Partition>,
    total: Option<isize>,
) -> Result<(), ExternalError>

pub fn save_topic_cache(
    &mut self,
    connection_id: isize,
    topic_name: String,
    fetch_mode: FetchMode,
    fetch_value: Option<i64>,
    default_page_size: u16,
    last_updated: Option<i64>,
) -> Result<(), ExternalError>

pub fn delete_topic_cache(
    &mut self,
    connection_id: isize,
    topic_name: &String,
) -> Result<(), ExternalError>

pub fn delete_connection(&mut self, conn_id: isize) -> Result<usize, ExternalError>

pub fn find_topic_cache(&mut self, connection_id: isize, topic_name: &String) -> Option<KrustTopicCache>

pub fn find_topic(&mut self, conn_id: isize, topic_name: &String) -> Option<KrustTopic>

pub fn find_topics_by_connection(&mut self, conn_id: isize) -> Option<Vec<KrustTopic>>
```

### Data Structures

#### KrustConnection

```rust
#[derive(Debug, Clone, Default)]
pub struct KrustConnection {
    pub id: Option<isize>,
    pub name: String,
    pub brokers_list: String,
    pub security_type: KrustConnectionSecurityType,
    pub sasl_mechanism: Option<String>,
    pub sasl_username: Option<String>,
    pub sasl_password: Option<String>,
    pub color: Option<String>,
    pub timeout: Option<isize>,
}
```

#### KrustTopic

```rust
#[derive(Debug, Clone, Default)]
pub struct KrustTopic {
    pub connection_id: Option<isize>,
    pub name: String,
    pub cached: Option<KrustTopicCache>,
    pub partitions: Vec<Partition>,
    pub total: Option<isize>,
    pub favourite: Option<bool>,
}
```

#### KrustMessage

```rust
#[derive(Debug, Clone, Default)]
pub struct KrustMessage {
    pub partition: Option<i32>,
    pub offset: i64,
    pub key: Option<String>,
    pub value: String,
    pub timestamp: Option<i64>,
    pub headers: Vec<KrustHeader>,
}
```

#### KrustHeader

```rust
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct KrustHeader {
    pub key: String,
    pub value: Option<String>,
}
```

#### Partition

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq)]
pub struct Partition {
    pub id: i32,
    pub offset_low: Option<i64>,
    pub offset_high: Option<i64>,
}
```

## Kafka Module

The Kafka module handles the Kafka protocol implementation.

### Core Types

```rust
// Kafka headers
pub struct KafkaHeaders {
    pub headers: Vec<(String, String)>,
}

// Kafka message
pub struct KafkaMessage {
    pub offset: i64,
    pub key: Option<Vec<u8>>,
    pub value: Option<Vec<u8>>,
    pub timestamp: Option<i64>,
    pub headers: KafkaHeaders,
}

// Kafka partitions
pub struct KafkaPartitions {
    pub partitions: Vec<i32>,
}

// Kafka offsets
pub struct KafkaOffsets {
    pub start_offset: i64,
    pub end_offset: i64,
}
```

### Kafka Operations

```rust
// Get broker information
pub fn list_all_brokers(&mut self) -> Result<Vec<KrustBroker>, ExternalError>

// Get topic information
pub fn list_all_topics(&mut self) -> Result<Vec<KrustTopic>, ExternalError>

// Get topic details
pub fn get_topic(&mut self, topic_name: &str) -> Result<KrustTopic, ExternalError>

// Create topic
pub fn create_topic(
    &mut self,
    topic_name: &str,
    num_partitions: i32,
    replication_factor: i32,
) -> Result<(), ExternalError>

// Delete topic
pub fn delete_topic(&mut self, topic_name: &str) -> Result<(), ExternalError>

// Get partitions for topic
pub fn get_partitions(&mut self, topic_name: &str) -> Result<Vec<i32>, ExternalError>

// Get offsets for topic
pub fn get_offsets(&mut self, topic_name: &str) -> Result<KrustOffsets, ExternalError>

// Fetch messages
pub fn fetch_messages(
    &mut self,
    topic_name: &str,
    partitions: &[i32],
    start_offset: i64,
    end_offset: i64,
) -> Result<Vec<KrustMessage>, ExternalError>

// Produce message
pub fn produce_message(
    &mut self,
    topic_name: &str,
    partition: i32,
    message: &KrustMessage,
) -> Result<(), ExternalError>
```

## Configuration Module

### Settings

```rust
pub struct Settings {
    pub cache_dir: String,
    pub theme: Theme,
    pub language: String,
    pub font_family: String,
    pub font_size: f32,
    // ... additional settings
}

impl Settings {
    pub fn read() -> Result<Self, ExternalError>
    pub fn write(&self) -> Result<(), ExternalError>
    pub fn reset() -> Result<(), ExternalError>
}
```

### Connection Configuration

```rust
pub struct ConnectionConfig {
    pub brokers_list: String,
    pub security_type: KrustConnectionSecurityType,
    pub sasl_mechanism: Option<String>,
    pub sasl_username: Option<String>,
    pub sasl_password: Option<String>,
    pub color: Option<String>,
    pub timeout: Option<isize>,
}
```

## UI Module

### Dialog Components

```rust
// Connection dialog
pub struct ConnectionDialog {
    // UI components for connection management
}

// Message viewer
pub struct MessageViewer {
    // UI components for message display
}

// Topic dialog
pub struct TopicDialog {
    // UI components for topic management
}

// Settings dialog
pub struct SettingsDialog {
    // UI components for settings
}
```

### UI Components

```rust
// Text box with syntax highlighting
pub struct TextBox {
    pub text: String,
    pub syntax: Syntax,
    pub font: Font,
}

// Dialog base
pub trait Dialog {
    fn show(&self) -> Result<(), ExternalError>;
    fn hide(&self);
    fn accept(&self) -> Result<(), ExternalError>;
    fn reject(&self);
}
```

## Task Management

### Task System

```rust
pub struct Task {
    pub id: TaskId,
    pub name: String,
    pub status: TaskStatus,
    pub progress: f32,
    pub message: String,
}

pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

pub struct TaskManager {
    pub tasks: Vec<Task>,
}

impl TaskManager {
    pub fn add_task(&mut self, task: Task)
    pub fn update_task(&mut self, id: TaskId, status: TaskStatus, progress: f32)
    pub fn get_task(&self, id: TaskId) -> Option<&Task>
    pub fn remove_task(&mut self, id: TaskId) -> bool
}
```

## Error Types

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum ExternalError {
    DisplayError(String, String),
    DatabaseError(String),
    KafkaError(String),
    IoError(String),
    Other(String),
}

impl std::fmt::Display for ExternalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DisplayError(msg, _) => write!(f, "{}", msg),
            Self::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            Self::KafkaError(msg) => write!(f, "Kafka error: {}", msg),
            Self::IoError(msg) => write!(f, "IO error: {}", msg),
            Self::Other(msg) => write!(f, "Other error: {}", msg),
        }
    }
}
```

## Database Schema

### Messages Database

```sql
CREATE TABLE messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    connection_id INTEGER NOT NULL,
    topic_name TEXT NOT NULL,
    partition INTEGER,
    offset INTEGER NOT NULL,
    key TEXT,
    value TEXT NOT NULL,
    timestamp INTEGER,
    headers TEXT,
    UNIQUE(connection_id, topic_name, partition, offset)
);
```

### Topics Database

```sql
CREATE TABLE topics (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    connection_id INTEGER NOT NULL,
    topic_name TEXT NOT NULL,
    total INTEGER,
    FOREIGN KEY(connection_id) REFERENCES connections(id)
);
```

### Connections Database

```sql
CREATE TABLE connections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    brokers_list TEXT NOT NULL,
    security_type TEXT NOT NULL,
    sasl_mechanism TEXT,
    sasl_username TEXT,
    sasl_password TEXT,
    color TEXT,
    timeout INTEGER
);
```

### Topic Cache Database

```sql
CREATE TABLE topic_cache (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    connection_id INTEGER NOT NULL,
    topic_name TEXT NOT NULL,
    fetch_mode TEXT NOT NULL,
    fetch_value INTEGER,
    default_page_size INTEGER,
    last_updated INTEGER,
    UNIQUE(connection_id, topic_name, fetch_mode, fetch_value)
);
```

## Usage Examples

### Creating a Connection

```rust
let mut repo = MessagesRepository::new(1, &"my-topic".to_string());
repo.init().unwrap();

// Save a connection
repo.save_connection(
    1,
    "Production Cluster".to_string(),
    "localhost:9092".to_string(),
    KrustConnectionSecurityType::PLAINTEXT,
    None,
    None,
    None,
    None,
    None,
).unwrap();
```

### Fetching Messages

```rust
let messages = repo.find_messages_paged(
    1,           // page number
    50,          // page size
    FetchMode::Tail,  // fetch newest messages
).unwrap();

for msg in messages {
    println!("Partition: {:?}, Offset: {}, Value: {}", 
             msg.partition, msg.offset, msg.value);
}
```

### Producing a Message

```rust
let message = KrustMessage {
    partition: Some(0),
    offset: 0,
    key: Some("my-key".to_string()),
    value: "Hello, Kafka!".to_string(),
    timestamp: Some(1234567890),
    headers: vec![],
};

repo.produce_message(
    "my-topic",
    0,
    &message,
).unwrap();
```

### Listing Topics

```rust
let topics = repo.find_topics_by_connection(1).unwrap();

for topic in topics {
    println!("Topic: {}", topic.name);
    println!("  Partitions: {:?}", topic.partitions);
}
```

## Best Practices

1. **Always initialize the repository** before use
2. **Use transactions** for batch operations
3. **Cache frequently accessed data** for performance
4. **Handle errors gracefully** using the ExternalError type
5. **Validate inputs** before operations
6. **Use connection pooling** for multiple operations

## Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repository_creation() {
        let repo = MessagesRepository::new(1, &"test".to_string());
        assert!(repo.connection_id == 1);
    }

    #[test]
    fn test_message_save() {
        // Test message saving logic
    }
}
```

## Additional Resources

- [Source Code](https://github.com/miguelbaldi/krust/tree/main/src/backend)
- [Rust Documentation](https://doc.rust-lang.org/)
- [Kafka Protocol](https://kafka.apache.org/protocol)
