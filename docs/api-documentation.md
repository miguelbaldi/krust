---
outline: deep
---

# API Documentation

This page documents the Rust API used by KRust for Kafka operations. All code
references point at the [repository source](https://github.com/miguelbaldi/krust/tree/main/src).

## Module Map

| Module                     | Responsibility                                          |
| -------------------------- | ------------------------------------------------------- |
| `src/main.rs`              | Entry point; tracing setup (`RUST_LOG` honored)         |
| `src/app.rs`               | libcosmic application, messages, menu actions           |
| `src/key_bind.rs`          | Keyboard bindings shared by menu and shortcuts dialog   |
| `src/i18n.rs`              | Fluent localization setup                               |
| `src/backend/config.rs`    | App directories, SQLite helpers, `ExternalError`, `State` |
| `src/backend/repository.rs`| `Repository` and `MessagesRepository` (persistence)    |
| `src/backend/kafka.rs`     | `KafkaBackend` (rdkafka operations, partitioning)       |
| `src/backend/settings.rs`  | `Settings`, `AppTheme`, `MessagesSortOrder`             |
| `src/backend/tasks.rs`     | Background task types and the event broadcast channel   |
| `src/backend/worker.rs`    | Tokio worker bridging backend tasks and the UI          |
| `src/ui/`                  | Dialogs, topic/message lists, viewer, task manager, etc.|

## Storage Layout

Application data lives in the platform's local data directory
(`~/.local/share/KRust` on Linux):

- **`application.db`** — connections, topics, and topic cache settings, managed by
  [`Repository`](#repository-applicationdb) through versioned migrations.
- **`cache/topic_<connection_id>_<topic>.db`** — one SQLite database per cached
  topic, managed by
  [`MessagesRepository`](#messagesrepository-per-topic-message-databases). The cache
  directory defaults to `~/.local/share/KRust/cache` (`Settings::cache_dir`).
- **`settings.json`** — user-configurable [settings](#settings).
- **`state.json`** — window geometry and maximized state ([`State`](#state-window-state)).

## Repository (application.db)

`Repository` (`src/backend/repository.rs`) is the application-level data access
layer for connections, topics, and cache settings.

### Core Methods

```rust
impl Repository {
    pub fn new() -> Self
    pub fn new_with_name(database_name: String) -> Self

    /// Apply migrations (kr_connection, kr_topic, kr_topic_cache).
    /// On migration failure, backs up and rebuilds the database automatically.
    pub fn init(&mut self) -> Result<(), ExternalError>

    pub fn connection_by_id(&mut self, id: isize) -> Option<KrustConnection>
    pub fn list_all_connections(&mut self) -> Result<Vec<KrustConnection>, ExternalError>

    /// Insert or update a connection (matched by id or name).
    pub fn save_connection(&mut self, konn: &KrustConnection) -> Result<KrustConnection, ExternalError>

    pub fn delete_connection(&mut self, conn_id: isize) -> Result<usize, ExternalError>

    /// Insert or update a topic's favourite flag.
    pub fn save_topic(&mut self, conn_id: isize, topic: &KrustTopic) -> Result<KrustTopic, ExternalError>

    pub fn save_topic_cache(
        &mut self,
        conn_id: isize,
        topic_name: String,
        cache: &KrustTopicCache,
    ) -> Result<KrustTopicCache, ExternalError>

    pub fn delete_topic_cache(
        &mut self,
        conn_id: isize,
        topic_name: String,
    ) -> Result<usize, ExternalError>

    pub fn find_topic_cache(&mut self, conn_id: isize, topic_name: &String) -> Option<KrustTopicCache>
    pub fn find_topic(&mut self, conn_id: isize, topic_name: &String) -> Option<KrustTopic>

    /// All topics of a connection, joined with their cache settings.
    pub fn find_topics_by_connection(&mut self, conn_id: isize) -> Result<Vec<KrustTopic>, ExternalError>
}
```

## MessagesRepository (per-topic message databases)

`MessagesRepository` owns one SQLite database per cached topic, named
`topic_<connection_id>_<topic_name>.db` inside `Settings::cache_dir`.

```rust
#[derive(Clone)]
pub struct MessagesRepository {
    pub topic_name: String,
    pub path: PathBuf,
    pub database_name: String,
    pub connection_id: isize,
}

impl MessagesRepository {
    pub fn new(connection_id: isize, topic_name: &String) -> Self
    pub fn from_filename(filename: String) -> Self

    pub fn get_connection(&self) -> Connection
    pub fn get_init_connection(&mut self) -> Connection

    /// Create the kr_message table if needed.
    pub fn init(&mut self) -> Result<(), ExternalError>
    pub fn destroy(&mut self) -> Result<(), ExternalError>

    /// Insert one message; headers are serialized as RON.
    pub fn save_message(
        &self,
        conn: &Connection,
        message: &KrustMessage,
    ) -> Result<KrustMessage, ExternalError>

    /// Count cached messages, optionally filtered by search and scope.
    pub fn count_messages(
        &mut self,
        search: Option<String>,
        scope: SearchScope,
    ) -> Result<isize, ExternalError>

    /// Low/high cached offsets per partition.
    pub fn find_offsets(&mut self) -> Result<Vec<Partition>, ExternalError>

    /// One page of cached messages with search, scope, and ordering.
    /// Emits throttled progress events on the given task while reading.
    pub fn find_messages_paged(
        &mut self,
        task: Task,
        page: isize,
        page_size: u16,
        order: Option<MessagesSearchOrder>,
        search: Option<String>,
        scope: SearchScope,
    ) -> Result<Vec<KrustMessage>, ExternalError>
}
```

## Data Structures

### KrustConnection

```rust
#[derive(Debug, Clone, Default)]
pub struct KrustConnection {
    pub id: Option<isize>,
    pub name: String,
    pub brokers_list: String,
    pub security_type: KrustConnectionSecurityType,
    pub sasl_mechanism: Option<String>,
    pub sasl_username: Option<String>,
    /// Real SASL password, stored as-is in the legacy `saslPassword` column.
    pub sasl_password: Option<String>,
    pub color: Option<String>,
    pub timeout: Option<isize>,
}

#[derive(Default)]
pub enum KrustConnectionSecurityType {
    #[default]
    PLAINTEXT,
    SASL_PLAINTEXT,
}
```

### KrustTopic and KrustTopicCache

```rust
#[derive(Debug, Default, Clone, PartialEq, PartialOrd, Eq)]
pub struct KrustTopic {
    pub connection_id: Option<isize>,
    pub name: String,
    pub cached: Option<KrustTopicCache>,
    pub partitions: Vec<Partition>,
    pub total: Option<isize>,
    pub favourite: Option<bool>,
}

#[derive(Debug, Default, Clone, PartialEq, PartialOrd, Eq)]
pub struct KrustTopicCache {
    pub connection_id: isize,
    pub topic_name: String,
    pub fetch_mode: FetchMode,
    pub default_page_size: u16,
    pub last_updated: Option<i64>,
}

#[derive(Default)]
pub enum FetchMode {
    #[default]
    All,                            // displayed as "All"
    Tail { count: i64 },            // displayed as "Newest"
    Head { count: i64 },            // displayed as "Oldest"
    FromTimestamp { from: i64 },    // displayed as "From date/time"
    IntervalTimestamp { from: i64, to: i64 },  // displayed as "Date/time interval"
}
```

### Messages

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

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct KrustHeader {
    pub key: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq)]
pub struct Partition {
    pub id: i32,
    pub offset_low: Option<i64>,
    pub offset_high: Option<i64>,
}
```

### Search and Ordering

```rust
#[derive(Debug, Clone)]
pub struct MessagesSearchOrder {
    pub column: String,
    pub order: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchScope {
    #[default]
    Value,        // value LIKE :search
    Headers,      // headers LIKE :search
    ValueHeaders, // value LIKE :search OR headers LIKE :search
}
```

## KafkaBackend

`KafkaBackend` (`src/backend/kafka.rs`) wraps rdkafka clients for one connection.
All broker operations are async and run on the tokio worker.

```rust
#[derive(Debug, Clone)]
pub struct KafkaBackend {
    pub config: KrustConnection,
}

impl KafkaBackend {
    pub fn new(config: &KrustConnection) -> Self

    /// Create a topic on the broker via the admin client.
    pub async fn create_topic(self, request: &CreateTopicRequest) -> Result<bool, ExternalError>

    /// Delete a topic on the broker.
    pub async fn delete_topic(self, topic_name: String) -> Result<bool, ExternalError>

    /// List all topics with partition information from broker metadata.
    pub async fn list_topics(&self) -> Result<Vec<KrustTopic>, ExternalError>

    /// Partitions (and cached offsets) for a topic.
    pub async fn fetch_partitions(&self, topic: &String) -> Vec<Partition>

    /// Send one or more messages through a threaded producer.
    /// Without an explicit partition, the custom KeyPartitioner
    /// ("by key" mode) applies Kafka-standard murmur2 hashing.
    /// Flushes and waits for delivery (30 s) before returning.
    pub async fn send_messages(
        &self,
        topic: &String,
        messages: &[KrustMessage],
        task: Option<Task>,
    )

    /// Count messages in a topic (live), optionally capped and
    /// restricted to specific partitions/fetch direction.
    pub async fn topic_message_count(
        &self,
        topic: &String,
        fetch: Option<KafkaFetch>,
        max_messages: Option<i64>,
        current_partitions: Option<Vec<Partition>>,
    ) -> KrustTopic

    /// Fetch messages live from the broker for a task.
    pub async fn list_messages_for_topic(
        &self,
        task: Task,
        topic: &String,
        fetch: Option<KafkaFetch>,
        max_messages: Option<i64>,
    ) -> Result<Vec<KrustMessage>, ExternalError>

    /// Build the topic-partition list for a cache request.
    pub async fn fetch_and_build_partition_list<'a>(
        &self,
        request: &'a CacheMessagesRequest<'a>,
    ) -> TopicPartitionList

    /// Cache a topic's messages into its MessagesRepository; returns duration.
    pub async fn cache_messages<'a>(
        &self,
        request: &'a CacheMessagesRequest<'a>,
    ) -> Result<Duration, ExternalError>
}
```

### Supporting Types

```rust
#[derive(Default)]
pub enum KafkaFetch {
    #[default]
    Newest,
    Oldest,
}

#[derive(Debug, Clone)]
pub struct CreateTopicRequest {
    pub name: String,
    pub partition_count: u16,
    pub replica_count: u8,
}

#[derive(Clone)]
pub struct CacheMessagesRequest<'a> {
    pub task: Task,
    pub cache_settings: KrustTopicCache,
    pub messages_repository: &'a MessagesRepository,
    pub refresh: bool,
}
```

The producer uses a custom `KeyPartitioner` implementing Kafka's murmur2 partition
math; unit tests in `src/backend/kafka.rs` cover the official Kafka test vectors
and partitioner determinism.

## Settings

```rust
/// Application global settings (settings.json).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub cache_dir: String,
    pub is_full_timestamp: bool,
    pub messages_sort_column: String,
    pub messages_sort_column_order: String,
    pub threads_number: u8,
    pub default_connection_timeout: usize,
    pub theme: AppTheme,
}

impl Settings {
    pub fn read() -> Result<Self, ExternalError>
    pub fn write(&self) -> Result<(), ExternalError>
    pub fn timestamp_formatter(&self) -> String
}

pub enum AppTheme {
    #[default]
    System, // follow the desktop theme
    Dark,
    Light,
}

pub enum MessagesSortOrder {
    Ascending,
    Descending,
    #[default]
    Default,
}
```

Defaults: cache directory under the application data directory, sort column
`Offset` in `Default` order, 4 worker threads, 5 s connection timeout, `System`
theme.

## State (window state)

```rust
/// Not user-configurable; stored as JSON in state.json.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub width: i32,
    pub height: i32,
    pub is_maximized: bool,
}
```

## ExternalError

All fallible backend operations return `ExternalError`
(`src/backend/config.rs`), built with `thiserror`:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ExternalError {
    #[error(transparent)]
    ParallelismError(#[from] tokio::task::JoinError),
    #[error(transparent)]
    FileSystemError(#[from] std::io::Error),
    #[error(transparent)]
    DatabaseError(#[from] rusqlite::Error),
    #[error(transparent)]
    DatabaseMigrationError(#[from] rusqlite_migration::Error),
    #[error(transparent)]
    KafkaUnexpectedError(#[from] KafkaError),
    #[error("headers serialization error")]
    HeadersError(#[from] SpannedError),
    #[error("configuration error: `{0}`")]
    ConfigurationError(String),
    #[error("error caching messages for topic {0}, duration: {1}")]
    CachingError(String, String),
    #[error("Error {0}: {1}")]
    DisplayError(String, String),
}
```

## Background Tasks

Tasks coordinate long-running broker operations with the UI
(`src/backend/tasks.rs`):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskVariant {
    FetchMessages,
    SendMessages,
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,                            // UUID v4
    pub variant: TaskVariant,
    pub name: Option<String>,
    pub token: Option<CancellationToken>,      // tokio-util cancellation
}

#[derive(Debug, Clone)]
pub enum TaskEvent {
    AddTask(Task),
    Progress { id: String, fraction: f64 },
    RemoveTask { id: String },
    RefreshTopicTab { connection_id: isize, topic_name: String },
}

/// Broadcast channel (capacity 256) the UI task manager subscribes to.
pub static TASK_EVENTS: LazyLock<broadcast::Sender<TaskEvent>>;

pub fn emit(event: TaskEvent);

/// Emit Progress only when `fraction` advanced by at least 1 % from the
/// last emitted value (`*last`, starting at f64::NEG_INFINITY); 1.0 always passes.
pub fn emit_progress_throttled(id: &str, fraction: f64, last: &mut f64);
```

Progress is throttled so hot per-message loops (live fetch, cache write, send,
paged read) do not flood the channel and starve the UI subscription.

## Database Schema

### application.db (managed by migrations)

```sql
CREATE TABLE kr_connection (
    id INTEGER PRIMARY KEY,
    name TEXT UNIQUE,
    brokersList TEXT,
    securityType TEXT,
    saslMechanism TEXT,
    saslUsername TEXT,
    saslPassword TEXT,
    color TEXT DEFAULT NULL,
    timeout INT DEFAULT NULL
);

CREATE TABLE kr_topic (
    connection_id INTEGER,
    name TEXT,
    cached INTEGER,
    favourite INTEGER DEFAULT 0,
    PRIMARY KEY (connection_id, name),
    FOREIGN KEY (connection_id) REFERENCES kr_connection(id) ON DELETE CASCADE
);

CREATE TABLE kr_topic_cache (
    connection_id INTEGER,
    topic_name TEXT,
    fetch_mode TEXT,
    last_updated INTEGER,
    default_page_size INTEGER,
    PRIMARY KEY (connection_id, topic_name),
    FOREIGN KEY (connection_id, topic_name)
        REFERENCES kr_topic(connection_id, name) ON DELETE CASCADE
);
```

### `topic_<connection_id>_<topic>.db` (per cached topic)

```sql
CREATE TABLE IF NOT EXISTS kr_message (
    partition INTEGER,
    offset INTEGER,
    key TEXT,
    value TEXT,
    timestamp INTEGER,
    headers TEXT,  -- serialized Vec<KrustHeader> as RON
    PRIMARY KEY (partition, offset)
);
```

## Usage Examples

::: warning
KRust is a binary crate (no `lib.rs`), so these types are internal to the
application. The examples show the crate-internal call patterns used by the UI,
for contributors and for understanding the code — they are not a publishable
library API.
:::

### Saving a Connection

```rust
use backend::{
    repository::{KrustConnection, KrustConnectionSecurityType, Repository},
};

let mut repo = Repository::new();
repo.init()?;

let conn = repo.save_connection(&KrustConnection {
    name: "Local cluster".to_string(),
    brokers_list: "localhost:9092".to_string(),
    security_type: KrustConnectionSecurityType::PLAINTEXT,
    ..Default::default()
})?;

let topics = repo.find_topics_by_connection(conn.id.unwrap())?;
```

### Talking to the Broker

```rust
use backend::kafka::{CreateTopicRequest, KafkaBackend};

let backend = KafkaBackend::new(&conn);

backend
    .create_topic(&CreateTopicRequest {
        name: "my-topic".to_string(),
        partition_count: 3,
        replica_count: 1,
    })
    .await?;

let topics = backend.list_topics().await?;
```

### Sending Messages

```rust
use backend::repository::KrustMessage;

backend
    .send_messages(
        &"my-topic".to_string(),
        &[
            KrustMessage {
                key: Some("my-key".to_string()),
                value: "Hello, Kafka!".to_string(),
                ..Default::default()
            },
            // No partition set -> "by key" murmur2 partitioning applies.
        ],
        Some(task),
    )
    .await;
```

### Caching Messages Locally

```rust
use backend::repository::MessagesRepository;

let mrepo = MessagesRepository::new(conn.id.unwrap(), &"my-topic".to_string());
mrepo.init()?;

let messages = backend
    .list_messages_for_topic(
        task,
        &"my-topic".to_string(),
        Some(KafkaFetch::Newest),
        Some(100),
    )
    .await?;

// Persist through the repository with a held connection.
let db = mrepo.get_connection();
for message in &messages {
    mrepo.save_message(&db, message)?;
}
```

## Testing

```bash
cargo test          # unit tests (Kafka partition math, partitioner, repository)
just check          # clippy with -D warnings (as CI runs it)
just test           # test suite via the justfile
```

## Additional Resources

- [Source Code](https://github.com/miguelbaldi/krust/tree/main/src)
- [rdkafka (rust-rdkafka)](https://github.com/fede1024/rust-rdkafka)
- [Apache Kafka Protocol](https://kafka.apache.org/protocol)
- [Rust Documentation](https://doc.rust-lang.org/)
