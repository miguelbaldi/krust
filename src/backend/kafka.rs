// Copyright (c) 2024, 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
// this source code is governed by the GPL-3.0 license that can be
// found in the COPYING file.

use futures::future;
use rdkafka::admin::{AdminClient, AdminOptions, NewTopic, TopicReplication};
use rdkafka::client::{ClientContext, DefaultClientContext};
use rdkafka::config::{ClientConfig, FromClientConfigAndContext, RDKafkaLogLevel};
use rdkafka::consumer::BaseConsumer;
use rdkafka::consumer::{Consumer, ConsumerContext};
use rdkafka::error::{KafkaError, KafkaResult};
use rdkafka::message::{Header, Headers, OwnedHeaders};

use rand::Rng;
use rdkafka::producer::{
    BaseRecord, DeliveryResult, PARTITION_UA, Partitioner, Producer, ProducerContext,
    ThreadedProducer,
};
use rdkafka::topic_partition_list::TopicPartitionList;
use rdkafka::{Message, Offset};
use tokio::select;
use tokio::sync::mpsc::{self, Receiver, Sender};

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tracing::{debug, info, trace, warn};

use super::config::ExternalError;
use super::repository::{
    FetchMode, KrustConnection, KrustConnectionSecurityType, KrustHeader, KrustMessage, KrustTopic,
    KrustTopicCache, MessagesRepository, Partition,
};
use super::settings::Settings;
use super::tasks::{Task, TaskEvent, emit, emit_progress_throttled};

const GROUP_ID: &str = "krust-kafka-client";

// rdkafka: begin

// A context can be used to change the behavior of producers and consumers by adding callbacks
// that will be executed by librdkafka.
// This particular context sets up custom callbacks to log rebalancing events.
struct CustomContext;

impl ClientContext for CustomContext {}

impl ConsumerContext for CustomContext {
    fn commit_callback(&self, result: KafkaResult<()>, _offsets: &TopicPartitionList) {
        info!("Committing offsets: {:?}", result);
    }
}

// A type alias with your custom consumer can be created for convenience.
type LoggingConsumer = BaseConsumer<CustomContext>;

// rdkafka: end

// Kafka-standard murmur2 hash — the same algorithm as Kafka-Java's
// DefaultPartitioner and librdkafka's murmur2_random: seed 0x9747b28c,
// little-endian 4-byte chunks, Java-style tail handling. Returns the raw
// u32; apply the positivity mask ((hash & 0x7fffffff) % partition_cnt)
// for partition selection.
fn murmur2(data: &[u8]) -> u32 {
    const SEED: u32 = 0x9747_b28c;
    const M: u32 = 0x5bd1_e995;
    const R: u32 = 24;
    let len = data.len();
    let mut h = SEED ^ (len as u32);

    let nblocks = len / 4;
    for block in 0..nblocks {
        let i = block * 4;
        let mut k = (data[i] as u32)
            | ((data[i + 1] as u32) << 8)
            | ((data[i + 2] as u32) << 16)
            | ((data[i + 3] as u32) << 24);
        k = k.wrapping_mul(M);
        k ^= k >> R;
        k = k.wrapping_mul(M);
        h = h.wrapping_mul(M);
        h ^= k;
    }

    let tail = nblocks * 4;
    let remainder = len & 3;
    if remainder >= 3 {
        h ^= (data[tail + 2] as u32) << 16;
    }
    if remainder >= 2 {
        h ^= (data[tail + 1] as u32) << 8;
    }
    if remainder >= 1 {
        h ^= data[tail] as u32;
        h = h.wrapping_mul(M);
    }

    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^= h >> 15;
    h
}

/// Partitioner for "By key" sends: Kafka-standard murmur2 hash of the
/// message key; messages without a key get a random partition. Called on
/// librdkafka's internal thread — must not block.
struct KeyPartitioner;

impl Partitioner for KeyPartitioner {
    fn partition(
        &self,
        _topic_name: &str,
        key: Option<&[u8]>,
        partition_cnt: i32,
        is_partition_available: impl Fn(i32) -> bool,
    ) -> i32 {
        // [send-diag] Temporary instrumentation for the Windows by-key bug;
        // remove once the root cause is confirmed.
        info!(
            "[send-diag] partitioner called: key={:?} ({} bytes), partition_cnt={partition_cnt}",
            key.map(String::from_utf8_lossy),
            key.map_or(0, |k| k.len()),
        );
        if partition_cnt <= 0 {
            warn!("[send-diag] partition_cnt <= 0 -> PARTITION_UA");
            return PARTITION_UA;
        }
        let cnt = partition_cnt as usize;
        let start = match key {
            Some(k) if !k.is_empty() => {
                let hash = murmur2(k);
                let masked = hash & 0x7fff_ffff;
                let idx = (masked % partition_cnt as u32) as usize;
                info!("[send-diag] murmur2={hash} (0x{hash:08x}), masked={masked}, start={idx}");
                idx
            }
            _ => {
                let idx = rand::thread_rng().gen_range(0..cnt);
                info!("[send-diag] keyless message -> random start={idx}");
                idx
            }
        };
        // Bounded scan for the first partition with an active leader,
        // starting at `start`.
        for offset in 0..cnt {
            let idx = (start + offset) % cnt;
            if is_partition_available(idx as i32) {
                info!("[send-diag] selected partition={idx} after {offset} probe(s)");
                return idx as i32;
            }
            warn!("[send-diag] partition {idx}: no active leader");
        }
        warn!("[send-diag] no partition has an active leader -> PARTITION_UA");
        PARTITION_UA
    }
}

/// Producer context registering [`KeyPartitioner`]. Delivery failures are
/// logged here; `send_messages` waits for delivery via `flush` before the
/// producer is dropped.
struct SendContext {
    partitioner: KeyPartitioner,
}

impl ClientContext for SendContext {}

impl ProducerContext<KeyPartitioner> for SendContext {
    type DeliveryOpaque = ();

    fn delivery(&self, delivery_result: &DeliveryResult<'_>, _opaque: ()) {
        // [send-diag] Temporary instrumentation for the Windows by-key bug;
        // remove once the root cause is confirmed.
        match delivery_result {
            Ok(message) => info!(
                "[send-diag] delivered: topic={} partition={} offset={}",
                message.topic(),
                message.partition(),
                message.offset()
            ),
            Err((error, _)) => warn!("[send-diag] delivery failed: {error}"),
        }
    }

    fn get_custom_partitioner(&self) -> Option<&KeyPartitioner> {
        Some(&self.partitioner)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, strum::EnumString, strum::Display)]
pub enum KafkaFetch {
    #[default]
    Newest,
    Oldest,
}

impl KafkaFetch {
    pub const VALUES: [Self; 2] = [Self::Newest, Self::Oldest];
}

#[derive(Debug, Clone)]
pub struct CreateTopicRequest {
    pub name: String,
    pub partition_count: u16,
    pub replica_count: u8,
}

#[derive(Debug, Clone)]
pub struct KafkaBackend {
    pub config: KrustConnection,
}

#[derive(Clone)]
pub struct CacheMessagesRequest<'a> {
    pub task: Task,
    pub cache_settings: KrustTopicCache,
    pub messages_repository: &'a MessagesRepository,
    pub refresh: bool,
}

impl KafkaBackend {
    pub fn new(config: &KrustConnection) -> Self {
        Self {
            config: config.clone(),
        }
    }
    fn timeout(&self) -> Duration {
        let default_timeout = Settings::read()
            .unwrap_or_default()
            .default_connection_timeout as u64;
        let timeout = Duration::from_secs(
            self.config
                .timeout
                .map(|t| t.try_into().unwrap_or(default_timeout))
                .unwrap_or(default_timeout),
        );
        info!("kafka::connection::timeout: {:?}", timeout);
        timeout
    }
    fn create_config(&self) -> ClientConfig {
        let mut config = ClientConfig::new();
        match self.config.security_type {
            KrustConnectionSecurityType::SASL_PLAINTEXT => {
                config
                    .set("bootstrap.servers", self.config.brokers_list.clone())
                    .set("group.id", GROUP_ID)
                    .set("enable.partition.eof", "false")
                    .set("session.timeout.ms", "6000")
                    .set("enable.auto.commit", "false")
                    .set("message.timeout.ms", "10000")
                    //.set("statistics.interval.ms", "30000")
                    .set("auto.offset.reset", "earliest")
                    .set("security.protocol", self.config.security_type.to_string())
                    .set(
                        "sasl.mechanisms",
                        self.config.sasl_mechanism.clone().unwrap_or_default(),
                    )
                    .set(
                        "sasl.username",
                        self.config.sasl_username.clone().unwrap_or_default(),
                    )
                    .set(
                        "sasl.password",
                        self.config.sasl_password.clone().unwrap_or_default(),
                    )
                    //.set("sasl.jaas.config", self.config.jaas_config.clone().unwrap_or_default())
                    .set_log_level(RDKafkaLogLevel::Debug)
            }
            _ => {
                config
                    .set("bootstrap.servers", self.config.brokers_list.clone())
                    .set("group.id", GROUP_ID)
                    .set("enable.partition.eof", "false")
                    .set("session.timeout.ms", "6000")
                    .set("enable.auto.commit", "false")
                    .set("message.timeout.ms", "10000")
                    //.set("statistics.interval.ms", "30000")
                    .set("auto.offset.reset", "earliest")
            }
        }
        .to_owned()
    }
    fn producer(&self) -> Result<ThreadedProducer<SendContext, KeyPartitioner>, KafkaError> {
        let context = SendContext {
            partitioner: KeyPartitioner,
        };
        self.create_config().create_with_context(context)
    }
    fn consumer<C, T>(&self, context: C) -> KafkaResult<T>
    where
        C: ClientContext,
        T: FromClientConfigAndContext<C>,
    {
        self.create_config().create_with_context(context)
    }
    fn create_admin_client(&self) -> Result<AdminClient<DefaultClientContext>, KafkaError> {
        self.create_config().create()
        //.expect("admin client creation failed")
    }

    pub async fn create_topic(self, request: &CreateTopicRequest) -> Result<bool, ExternalError> {
        let admin_client = self.create_admin_client()?;
        let opts = AdminOptions::new().operation_timeout(Some(self.timeout()));
        let topic = NewTopic::new(
            &request.name,
            request.partition_count as i32,
            TopicReplication::Fixed(request.replica_count as i32),
        );
        admin_client.create_topics(vec![&topic], &opts).await?;
        Ok(true)
    }

    pub async fn delete_topic(self, topic_name: String) -> Result<bool, ExternalError> {
        let admin_client = self.create_admin_client()?;
        let opts = AdminOptions::new().operation_timeout(Some(self.timeout()));
        admin_client
            .delete_topics(&[topic_name.as_str()], &opts)
            .await?;
        Ok(true)
    }

    pub async fn list_topics(&self) -> Result<Vec<KrustTopic>, ExternalError> {
        let context = CustomContext;
        let consumer: LoggingConsumer = self
            .consumer(context)
            .map_err(ExternalError::KafkaUnexpectedError)?;

        debug!("Consumer created");
        let metadata = consumer
            .fetch_metadata(None, self.timeout())
            .map_err(ExternalError::KafkaUnexpectedError)?;

        let mut topics = vec![];
        for topic in metadata.topics() {
            let mut partitions = vec![];
            for partition in topic.partitions() {
                partitions.push(Partition {
                    id: partition.id(),
                    offset_low: None,
                    offset_high: None,
                });
            }

            topics.push(KrustTopic {
                connection_id: self.config.id,
                name: topic.name().to_string(),
                cached: None,
                partitions,
                total: None,
                favourite: None,
            });
        }
        Ok(topics)
    }

    pub async fn fetch_partitions(&self, topic: &String) -> Vec<Partition> {
        info!("fetching partitions from topic {}", topic);
        let context = CustomContext;
        let consumer: LoggingConsumer = self.consumer(context).expect("Consumer creation failed");

        debug!("Consumer created");

        let metadata = consumer
            .fetch_metadata(Some(topic.as_str()), self.timeout())
            .expect("Failed to fetch metadata");

        let mut partitions = vec![];
        match metadata.topics().first() {
            Some(t) => {
                for partition in t.partitions() {
                    let (low, high) = consumer
                        .fetch_watermarks(t.name(), partition.id(), self.timeout())
                        .unwrap_or((-1, -1));
                    trace!(
                        "Low watermark: {}  High watermark: {} (difference: {})",
                        low,
                        high,
                        high - low
                    );
                    let part = Partition {
                        id: partition.id(),
                        offset_low: Some(low),
                        offset_high: Some(high),
                    };
                    partitions.push(part);
                }
            }
            None => warn!(""),
        }
        partitions
    }
    pub async fn send_messages(
        &self,
        topic: &String,
        messages: &[KrustMessage],
        task: Option<Task>,
    ) {
        info!("[send_messages] creating producer for topic {}", topic);
        let producer = self.producer().expect("Producer creation failed");

        debug!("[send_messages] producer created");
        let total = messages.len();
        let mut last_progress = f64::NEG_INFINITY;
        for (idx, message) in messages.iter().enumerate() {
            let mut kheaders = OwnedHeaders::new();
            for h in message.headers.clone().iter() {
                let value = h.value.as_ref();
                let key = h.key.as_str();
                let header = Header { key, value };
                kheaders = kheaders.insert(header);
            }
            let key = message.key.clone().unwrap_or_default();
            // [send-diag] Temporary instrumentation for the Windows by-key
            // bug; remove once the root cause is confirmed.
            info!(
                "[send-diag] enqueue #{}: key_len={}, explicit_partition={:?}",
                idx + 1,
                key.len(),
                message.partition
            );
            let mut record = BaseRecord::to(topic)
                .payload(&message.value)
                .key(&key)
                .headers(kheaders);
            // Without an explicit partition, librdkafka runs the custom
            // KeyPartitioner ("By key" mode).
            if let Some(partition) = message.partition {
                record = record.partition(partition);
            }
            if let Err((error, _)) = producer.send(record) {
                warn!("[send_messages] failed to enqueue message: {}", error);
            }
            trace!("Message sent, index {}", idx);
            if let Some(task) = &task {
                let progress_step = ((idx + 1) as f64 * 1.0) / (total as f64 * 1.0);
                emit_progress_throttled(&task.id, progress_step, &mut last_progress);
            }
        }
        if total > 0 {
            // Wait for enqueued messages to be delivered before the producer is
            // dropped (delivery failures are logged by SendContext::delivery).
            // [send-diag] Temporary instrumentation for the Windows by-key bug;
            // remove once the root cause is confirmed.
            let started = Instant::now();
            info!("[send-diag] flush: waiting for {total} message(s) on {topic}");
            if let Err(error) = producer.flush(Duration::from_secs(30)) {
                warn!(
                    "[send-diag] flush error after {:?} for {total} message(s) on {topic}: {error}",
                    started.elapsed()
                );
            } else {
                info!(
                    "[send-diag] flush ok: {total} message(s) in {:?}",
                    started.elapsed()
                );
            }
        }
        if total == 0
            && let Some(task) = &task
        {
            emit(TaskEvent::Progress {
                id: task.id.clone(),
                fraction: 1.0,
            });
        }
    }

    pub async fn topic_message_count(
        &self,
        topic: &String,
        fetch: Option<KafkaFetch>,
        max_messages: Option<i64>,
        current_partitions: Option<Vec<Partition>>,
    ) -> KrustTopic {
        info!(
            "couting messages for topic {}, fetch {:?}, max messages {:?}",
            topic, fetch, max_messages
        );

        let mut message_count: i64 = 0;
        let partitions = &self.fetch_partitions(topic).await;
        let mut result = current_partitions.clone().unwrap_or_default();
        let cpartitions = &current_partitions.unwrap_or_default().clone();
        let fetch = fetch.unwrap_or_default();
        let max_messages: i64 = max_messages.unwrap_or_default();

        let part_map = cpartitions
            .iter()
            .map(|p| (p.id, p))
            .collect::<HashMap<_, _>>();

        for p in partitions {
            if !cpartitions.is_empty() {
                let low = match part_map.get(&p.id) {
                    Some(part) => {
                        let o = part.offset_high.unwrap_or(p.offset_low.unwrap());
                        if o < p.offset_low.unwrap() {
                            p.offset_low.unwrap()
                        } else {
                            o
                        }
                    }
                    None => {
                        result.push(Partition {
                            id: p.id,
                            offset_low: p.offset_low,
                            offset_high: None,
                        });
                        p.offset_low.unwrap()
                    }
                };
                message_count += p.offset_high.unwrap_or_default() - low;
            } else {
                let (low, high) = match fetch {
                    KafkaFetch::Newest => {
                        let low = p.offset_high.unwrap_or(max_messages) - max_messages;
                        debug!(
                            "Newest::[low={},new_low={},high={},max={}]",
                            p.offset_low.unwrap_or_default(),
                            low,
                            p.offset_high.unwrap_or_default(),
                            max_messages
                        );
                        if max_messages > 0
                            && p.offset_high.unwrap_or_default() >= max_messages
                            && low >= p.offset_low.unwrap_or_default()
                        {
                            (low, p.offset_high.unwrap_or_default())
                        } else {
                            (
                                p.offset_low.unwrap_or_default(),
                                p.offset_high.unwrap_or_default(),
                            )
                        }
                    }
                    KafkaFetch::Oldest => {
                        let high = p.offset_low.unwrap_or_default() + max_messages;
                        debug!(
                            "Oldest::[low={},high={},new_high={},max={}]",
                            p.offset_low.unwrap_or_default(),
                            p.offset_high.unwrap_or_default(),
                            high,
                            max_messages
                        );
                        if max_messages > 0
                            && p.offset_low.unwrap_or_default() < high
                            && high <= p.offset_high.unwrap_or_default()
                        {
                            (p.offset_low.unwrap_or_default(), high)
                        } else {
                            (
                                p.offset_low.unwrap_or_default(),
                                p.offset_high.unwrap_or_default(),
                            )
                        }
                    }
                };
                result.push(Partition {
                    id: p.id,
                    offset_low: Some(low),
                    offset_high: Some(high),
                });
                message_count += high - low;
            };
        }

        let output = KrustTopic {
            connection_id: None,
            name: topic.clone(),
            cached: None,
            partitions: if !result.is_empty() {
                result
            } else {
                partitions.clone()
            },
            total: Some(
                message_count
                    .try_into()
                    .expect("should return the total messages as usize"),
            ),
            favourite: None,
        };
        info!(
            "topic {} has {} messages: {:?}",
            topic, message_count, &output.partitions
        );
        output
    }
    /// Resolve, for every partition, the offset of the first message whose
    /// timestamp is at or after `millis` (epoch milliseconds). Returns an
    /// empty map when the broker lookup fails.
    fn resolve_offsets_for_timestamp(
        consumer: &LoggingConsumer,
        partitions: &[Partition],
        topic: &str,
        millis: i64,
    ) -> HashMap<i32, i64> {
        let mut tpl = TopicPartitionList::with_capacity(partitions.len());
        for p in partitions {
            tpl.add_partition_offset(topic, p.id, Offset::from_raw(millis))
                .expect("should add partition/offset to list");
        }
        let Ok(resolved) = consumer.offsets_for_times(tpl, Duration::from_secs(60)) else {
            warn!("offsets_for_times failed for topic {topic} at {millis}");
            return HashMap::new();
        };
        resolved
            .elements()
            .iter()
            .filter_map(|t| {
                // Sentinel offsets (e.g. `End` for a query timestamp past
                // the partition's last message) are not concrete positions:
                // drop them so callers fall back to the partition's high
                // watermark instead of bounding by a negative value.
                t.offset()
                    .to_raw()
                    .filter(|offset| *offset >= 0)
                    .map(|offset| (t.partition(), offset))
            })
            .collect()
    }
    pub async fn fetch_and_build_partition_list<'a>(
        &self,
        request: &'a CacheMessagesRequest<'a>,
    ) -> TopicPartitionList {
        let topic = &request.cache_settings.topic_name.clone();
        let fetch = request.cache_settings.fetch_mode;
        let refresh = request.refresh;
        let mut mrepo = request.messages_repository.clone();
        info!(
            "fetching and building partitions for topic {}, fetch mode {:?}",
            topic, fetch,
        );

        let context = CustomContext;
        let consumer: LoggingConsumer = self.consumer(context).expect("Consumer creation failed");
        let partitions = &self.fetch_partitions(topic).await;
        let mut partition_list = TopicPartitionList::with_capacity(partitions.len());
        if refresh {
            let cached_partitions = (mrepo).find_offsets().unwrap_or_default();
            let part_map = cached_partitions
                .iter()
                .map(|p| (p.id, p))
                .collect::<HashMap<_, _>>();
            partitions.iter().for_each(|p| {
                partition_list
                    .add_partition_offset(
                        topic,
                        p.id,
                        part_map
                            .get(&p.id)
                            .and_then(|cp| cp.offset_high)
                            .map(Offset::from_raw)
                            .unwrap_or(Offset::Beginning),
                    )
                    .expect("should add partition/offset to list");
            });
        } else {
            match fetch {
                FetchMode::All | FetchMode::Head { .. } => partitions.iter().for_each(|p| {
                    partition_list
                        .add_partition_offset(topic, p.id, Offset::Beginning)
                        .expect("should add partition/offset to list");
                }),
                FetchMode::Tail { count } => partitions.iter().for_each(|p| {
                    partition_list
                        .add_partition_offset(topic, p.id, Offset::OffsetTail(count))
                        .expect("should add partition/offset to list");
                }),
                FetchMode::FromTimestamp { from } | FetchMode::IntervalTimestamp { from, .. } => {
                    let resolved =
                        Self::resolve_offsets_for_timestamp(&consumer, partitions, topic, from);
                    partitions.iter().for_each(|p| {
                        if let Some(offset) = resolved.get(&p.id) {
                            partition_list
                                .add_partition_offset(topic, p.id, Offset::from_raw(*offset))
                                .expect("should add partition/offset to list");
                        }
                    });
                }
            };
        }

        info!("topic {} partition list {:?}", topic, partition_list);
        partition_list
    }
    pub async fn cache_messages<'a>(
        &self,
        request: &'a CacheMessagesRequest<'a>,
    ) -> Result<Duration, ExternalError> {
        let start_mark = Instant::now();
        let fetch = request.cache_settings.fetch_mode;
        let topic_name = request.cache_settings.topic_name.clone();
        let mrepo = request.messages_repository;
        let task = request.task.clone();
        let partitions = self.fetch_and_build_partition_list(request).await;
        let (total, partitions_list) = match fetch {
            FetchMode::All => {
                let result = self
                    .topic_message_count(&topic_name, None, None, None)
                    .await;
                info!("cache_messages[{:?}]::{:?}", fetch, &result.partitions);
                (result.total.unwrap_or_default(), result.partitions)
            }
            FetchMode::Head { count } => {
                let result = self
                    .topic_message_count(&topic_name, Some(KafkaFetch::Oldest), Some(count), None)
                    .await;
                (result.total.unwrap_or_default(), result.partitions)
            }
            FetchMode::Tail { count } => {
                let result = self
                    .topic_message_count(&topic_name, Some(KafkaFetch::Newest), Some(count), None)
                    .await;
                (result.total.unwrap_or_default(), result.partitions)
            }
            FetchMode::FromTimestamp { .. } => {
                let ts_partitions: Vec<Partition> = partitions
                    .elements()
                    .iter()
                    .map(|p| Partition {
                        id: p.partition(),
                        offset_high: p.offset().to_raw(),
                        offset_low: None,
                    })
                    .collect();
                let result = self
                    .topic_message_count(&topic_name, None, None, Some(ts_partitions.clone()))
                    .await;
                let parts: Vec<Partition> = self
                    .fetch_partitions(&topic_name)
                    .await
                    .iter()
                    .map(|fp| {
                        let p = ts_partitions.iter().find(|p| p.id == fp.id);
                        Partition {
                            id: fp.id,
                            offset_low: p.and_then(|p1| p1.offset_high),
                            offset_high: fp.offset_high,
                        }
                    })
                    .collect();
                debug!("from_timestamp partitions: {:?}", &parts);
                (result.total.unwrap_or_default(), parts)
            }
            FetchMode::IntervalTimestamp { from, to } => {
                let consumer: LoggingConsumer = self
                    .consumer(CustomContext)
                    .expect("Consumer creation failed");
                let fetched = self.fetch_partitions(&topic_name).await;
                let start =
                    Self::resolve_offsets_for_timestamp(&consumer, &fetched, &topic_name, from);
                let end = Self::resolve_offsets_for_timestamp(&consumer, &fetched, &topic_name, to);
                let parts: Vec<Partition> = fetched
                    .iter()
                    .map(|p| Partition {
                        id: p.id,
                        offset_low: start.get(&p.id).copied(),
                        offset_high: Some(
                            end.get(&p.id)
                                .copied()
                                .unwrap_or(p.offset_high.unwrap_or_default()),
                        ),
                    })
                    .collect();
                let total: isize = parts
                    .iter()
                    .filter_map(|p| {
                        let low = p.offset_low?;
                        let high = p.offset_high?;
                        Some((high - low).max(0))
                    })
                    .sum::<i64>()
                    .try_into()
                    .unwrap_or_default();
                debug!("interval partitions: {:?}", &parts);
                (total, parts)
            }
        };
        let part_last_offset_map = partitions_list
            .iter()
            .map(|p| (p.id, p.offset_high.unwrap_or_default()))
            .collect::<HashMap<_, _>>();
        let context = CustomContext;
        let consumer: LoggingConsumer = self.consumer(context).expect("Consumer creation failed");
        let consumer = Arc::new(consumer);
        consumer
            .assign(&partitions)
            .expect("Can't subscribe to partition list");
        let counter: Arc<AtomicIsize> = Arc::new(AtomicIsize::new(0));
        let (tx, rx) = mpsc::channel::<KrustMessage>(100);
        let writer_id = "worker-0".to_string();
        let writer_counter = Arc::new(AtomicIsize::new(0));
        let writer_task = task.clone();
        let writer_repo = mrepo.clone();
        let writer_token = writer_task.token.clone().unwrap();
        let last_offset_map = Arc::new(part_last_offset_map.clone());
        let writer_handle = tokio::spawn(async move {
            select! {
                _ = writer_token.cancelled() => {
                    info!("writer-{}::request with task {:?} cancelled", writer_id.clone(), &writer_task);
                    emit(TaskEvent::RemoveTask { id: writer_task.id.clone() });
                    // The token was cancelled
                }
                _result = KafkaBackend::db_writer_worker(
                    writer_id.clone(),
                    rx,
                    writer_task.clone(),
                    writer_counter,
                    writer_repo,
                    total,
                    last_offset_map,
                ) => {}
            }
        });
        let timeout = self
            .timeout()
            .clamp(Duration::from_secs(1), Duration::from_secs(10));
        let mk_consumer = |worker_id: String| {
            let timeout = Arc::new(timeout);
            let consumer = consumer.clone();
            let mcounter = counter.clone();
            let token = task.token.clone().unwrap();
            let tx = tx.clone();
            let consumer_task = task.clone();
            let last_offset_map = Arc::new(part_last_offset_map.clone());
            tokio::spawn(async move {
                select! {
                    _ = token.cancelled() => {
                        info!("consumer-{}::request with task {:?} cancelled", worker_id.clone(), &consumer_task);
                        emit(TaskEvent::RemoveTask { id: consumer_task.id.clone() });
                        // The token was cancelled
                    }
                    _result = KafkaBackend::consumer_worker(worker_id.clone(), timeout, tx, consumer, mcounter, total, last_offset_map) => {}
                }
            })
        };
        let max_threads = Settings::read()
            .map(|st| st.threads_number - 1)
            .unwrap_or(2) as usize;
        let num_partitions = partitions.count();
        let parallelism_factor = if num_partitions <= max_threads {
            num_partitions
        } else {
            max_threads
        };
        info!(
            "cache_messages::starting consumers with parallelism factor of {}",
            parallelism_factor
        );
        for res in
            future::join_all((0..parallelism_factor).map(|i| mk_consumer(format!("worker-{}", i))))
                .await
        {
            res.unwrap();
        }
        std::mem::drop(tx);
        match writer_handle.await {
            Err(e) => {
                let duration = start_mark.elapsed();
                let seconds = duration.as_secs() % 60;
                let minutes = (duration.as_secs() / 60) % 60;
                let hours = (duration.as_secs() / 60) / 60;
                let msg = format!(
                    "error caching messages for topic {}, duration: {}:{}:{}: {}",
                    topic_name, hours, minutes, seconds, e
                );
                core::result::Result::Err(ExternalError::CachingError(topic_name.clone(), msg))
            }
            Ok(_) => {
                let duration = start_mark.elapsed();
                info!(
                    "finished caching messages for topic {}, duration: {:?}",
                    topic_name, duration
                );
                core::result::Result::Ok(duration)
            }
        }
    }

    async fn db_writer_worker(
        worker_id: String,
        mut rx: Receiver<KrustMessage>,
        task: Task,
        counter: Arc<AtomicIsize>,
        repo: MessagesRepository,
        total: isize,
        part_last_offset_map: Arc<HashMap<i32, i64>>,
    ) {
        info!("Starting writer-{} total[{}]", worker_id, total);
        let conn = repo.get_connection();
        let mut last_progress = f64::NEG_INFINITY;
        // Start receiving messages
        while let Some(message) = rx.recv().await {
            trace!(
                "writer-{}::message with offset {} trying to save",
                worker_id, &message.offset
            );
            match repo.save_message(&conn, &message) {
                Ok(_) => {
                    trace!(
                        "writer-{}::message with offset {} saved",
                        worker_id, &message.offset
                    );
                }
                Err(err) => warn!(
                    "writer-{}::unable to save message with offset {}: {}",
                    worker_id,
                    &message.offset,
                    err.to_string()
                ),
            };
            let _previous_count = counter.fetch_add(1, Ordering::SeqCst);
            let current_count = counter.load(Ordering::SeqCst);
            let progress_step = ((current_count as f64) * 1.0) / ((total as f64) * 1.0);
            emit_progress_throttled(&task.id, progress_step, &mut last_progress);
            let current_offset = message.offset;
            let current_partition = message.partition.unwrap_or_default();
            let max_offset = *part_last_offset_map
                .get(&current_partition)
                .expect("should have partition last offset");
            trace!(
                "writer-{}::{}/{} [partition={}, offset={}, max_offset={}]",
                worker_id, current_count, total, current_partition, current_offset, max_offset
            );
        }
        info!("writer-{} finished", worker_id);
    }
    async fn consumer_worker(
        worker_id: String,
        timeout: Arc<Duration>,
        tx: Sender<KrustMessage>,
        consumer: Arc<BaseConsumer<CustomContext>>,
        mcounter: Arc<AtomicIsize>,
        total: isize,
        part_last_offset_map: Arc<HashMap<i32, i64>>,
    ) {
        let timeout = timeout.mul_f32(1.1);
        info!("Starting consumer-{}::timeout::{:?}", worker_id, timeout);
        let local_counter: Arc<AtomicIsize> = Arc::new(AtomicIsize::new(0));
        loop {
            match consumer.poll(timeout) {
                None => {
                    warn!("consumer-{} timeout", worker_id);
                    break;
                }
                Some(result) => match result {
                    Err(e) => warn!("Kafka Error: {}", e),
                    Ok(m) => {
                        let current_offset = m.offset();
                        let current_partition = m.partition();
                        let max_offset = *part_last_offset_map
                            .get(&current_partition)
                            .expect("should have partition last offset");
                        // `max_offset` is an exclusive upper bound for every
                        // mode: the high watermark for All/Tail/FromTimestamp
                        // (and the interval `to` bound, which is the first
                        // offset at/after `to`), `low + count` for Head. Use
                        // `<` so the message sitting exactly at the bound —
                        // whose timestamp is at/after `to` — is not cached.
                        if current_offset < max_offset {
                            let payload = match m.payload_view::<str>() {
                                None => "",
                                Some(Ok(s)) => s,
                                Some(Err(e)) => {
                                    warn!("Error while deserializing message payload: {:?}", e);
                                    ""
                                }
                            };
                            let key = match m.key_view::<str>() {
                                None => "",
                                Some(Ok(s)) => s,
                                Some(Err(e)) => {
                                    warn!("Error while deserializing message key: {:?}", e);
                                    ""
                                }
                            };
                            trace!(
                                "message received: topic: {}, partition: {}, offset: {}, timestamp: {:?}",
                                m.topic(),
                                m.partition(),
                                m.offset(),
                                m.timestamp()
                            );
                            let headers = if let Some(headers) = m.headers() {
                                let mut header_list: Vec<KrustHeader> = vec![];
                                for header in headers.iter() {
                                    let h = KrustHeader {
                                        key: header.key.to_string(),
                                        value: header.value.map(|v| {
                                            String::from_utf8(v.to_vec()).unwrap_or_default()
                                        }),
                                    };
                                    header_list.push(h);
                                }
                                header_list
                            } else {
                                vec![]
                            };
                            let message = KrustMessage {
                                partition: Some(m.partition()),
                                offset: m.offset(),
                                key: Some(key.to_string()),
                                timestamp: m.timestamp().to_millis(),
                                value: payload.to_string(),
                                headers,
                            };
                            match tx.send(message).await {
                                Err(e) => warn!(
                                    "consumer-{}::Problem sending message to writer: offset={}, {}",
                                    worker_id,
                                    m.offset(),
                                    e
                                ),
                                Ok(_) => trace!(
                                    "consumer-{}::Message sent to writer: offset={}",
                                    worker_id,
                                    m.offset()
                                ),
                            };
                            let _local = local_counter.fetch_add(1, Ordering::SeqCst);
                            let local = local_counter.load(Ordering::SeqCst);
                            let _num = mcounter.fetch_add(1, Ordering::SeqCst);
                            let num = mcounter.load(Ordering::SeqCst);

                            trace!(
                                "consumer-{}::{}/{} [partition={}, offset={}, max_offset={}]",
                                worker_id,
                                num,
                                total,
                                current_partition,
                                current_offset,
                                max_offset
                            );
                            if num >= total {
                                info!("consumer-{}::done::{}", worker_id, local);
                                break;
                            }
                        } else {
                            let local = local_counter.load(Ordering::SeqCst);
                            let global = mcounter.load(Ordering::SeqCst);
                            trace!(
                                "consumer-{}::larger_offset::[partition={}, offset={}/{}, local={}, global={}]",
                                worker_id,
                                current_partition,
                                current_offset,
                                max_offset,
                                local,
                                global
                            );
                            if global >= total {
                                debug!(
                                    "consumer-{}::done(larger_offset)::[partition={}, offset={}/{}, local={}, global={}]",
                                    worker_id,
                                    current_partition,
                                    current_offset,
                                    max_offset,
                                    local,
                                    global
                                );
                                break;
                            }
                        }
                    }
                },
            };
        }
        let c_val = local_counter.load(Ordering::SeqCst);
        info!("consumer-{} finished: {}", worker_id, c_val);
        std::mem::drop(tx);
    }
    pub async fn list_messages_for_topic(
        &self,
        task: Task,
        topic: &String,
        fetch: Option<KafkaFetch>,
        max_messages: Option<i64>,
    ) -> Result<Vec<KrustMessage>, ExternalError> {
        let start_mark = Instant::now();
        info!("starting listing messages for topic {}", topic);
        let topic_name = topic.as_str();
        let context = CustomContext;
        let consumer: LoggingConsumer = self.consumer(context).expect("Consumer creation failed");

        let mut counter = 0;

        let topic = self
            .topic_message_count(topic, fetch, max_messages, None)
            .await;
        let total = topic.total.unwrap_or_default();
        let partitions = topic.partitions.clone();

        let max_offset_map = partitions
            .clone()
            .into_iter()
            .map(|p| (p.id, p.offset_high.unwrap_or_default()))
            .collect::<HashMap<_, _>>();

        let mut partition_list = TopicPartitionList::with_capacity(partitions.capacity());
        for p in partitions.iter() {
            let offset = Offset::from_raw(p.offset_low.unwrap_or_default());
            partition_list
                .add_partition_offset(topic_name, p.id, offset)
                .unwrap();
        }
        info!("seeking partitions\n{:?}", partition_list);
        consumer
            .assign(&partition_list)
            .expect("Can't subscribe to partition list");

        let mut messages: Vec<KrustMessage> = Vec::with_capacity(total.cast_unsigned());
        let mut last_progress = f64::NEG_INFINITY;
        while counter < total {
            match consumer.poll(Duration::from_secs(5)) {
                None => warn!("Kafka timeout"),
                Some(result) => match result {
                    Err(e) => warn!("Kafka error: {}", e),
                    Ok(m) => {
                        let max_offset = match max_offset_map.get(&m.partition()) {
                            Some(max) => *max,
                            None => 0,
                        };
                        if m.offset() <= max_offset {
                            let payload = match m.payload_view::<str>() {
                                None => "",
                                Some(Ok(s)) => s,
                                Some(Err(e)) => {
                                    warn!("Error while deserializing message payload: {:?}", e);
                                    ""
                                }
                            };
                            let key = match m.key_view::<str>() {
                                None => "",
                                Some(Ok(s)) => s,
                                Some(Err(e)) => {
                                    warn!("Error while deserializing message key: {:?}", e);
                                    ""
                                }
                            };
                            trace!(
                                "key: '{:?}', payload: '{}', topic: {}, partition: {}, offset: {}, timestamp: {:?}",
                                key,
                                payload,
                                m.topic(),
                                m.partition(),
                                m.offset(),
                                m.timestamp()
                            );
                            let headers = if let Some(headers) = m.headers() {
                                let mut header_list: Vec<KrustHeader> = vec![];
                                for header in headers.iter() {
                                    let h = KrustHeader {
                                        key: header.key.to_string(),
                                        value: header.value.map(|v| {
                                            String::from_utf8(v.to_vec()).unwrap_or_default()
                                        }),
                                    };
                                    header_list.push(h);
                                }
                                header_list
                            } else {
                                vec![]
                            };
                            let message = KrustMessage {
                                partition: Some(m.partition()),
                                offset: m.offset(),
                                key: Some(key.to_string()),
                                timestamp: m.timestamp().to_millis(),
                                value: payload.to_string(),
                                headers,
                            };

                            messages.push(message);
                            counter += 1;
                            let progress_step = ((counter as f64) * 1.0) / ((total as f64) * 1.0);
                            emit_progress_throttled(&task.id, progress_step, &mut last_progress);
                        }
                    }
                },
            };
        }
        let duration = start_mark.elapsed();
        info!(
            "finished listing messages for topic {}, duration: {:?}",
            topic, duration
        );
        Ok(messages)
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyPartitioner, murmur2};
    use rdkafka::producer::{PARTITION_UA, Partitioner};

    #[test]
    fn murmur2_matches_kafka_test_vectors() {
        // Published Kafka murmur2 vectors (apache/kafka UtilsTest), signed i32.
        let cases: [(&[u8], i32); 6] = [
            (b"21", -973_932_308),
            (b"foobar", -790_332_482),
            (b"a-little-bit-long-string", -985_981_536),
            (b"a-little-bit-longer-string", -1_486_304_829),
            (
                b"lkjh234lh9fiuh90y23oiuhsafujhadof229phr9h19h89h8",
                -58_897_971,
            ),
            (b"abc", 479_470_107),
        ];
        for (input, expected) in cases {
            assert_eq!(
                murmur2(input) as i32,
                expected,
                "murmur2({:?}) diverged from the Kafka vector",
                input
            );
        }
    }

    #[test]
    fn partition_math_is_kafka_standard() {
        let key = b"2:01928aaa-bbbb-cccc-dddd-eeeeeeeeeeee";
        assert_eq!(murmur2(key), 989_609_914);
        assert_eq!(((murmur2(key) & 0x7fff_ffff) % 64) as i32, 58);
        assert_eq!(((murmur2(key) & 0x7fff_ffff) % 8) as i32, 2);
    }

    #[test]
    fn key_partitioner_is_deterministic_for_keys() {
        let partitioner = KeyPartitioner;
        let first = partitioner.partition("topic", Some(b"mykey"), 4, |_| true);
        let second = partitioner.partition("topic", Some(b"mykey"), 4, |_| true);
        assert_eq!(first, second);
        assert_eq!(
            first as usize,
            ((murmur2(b"mykey") & 0x7fff_ffff) % 4) as usize
        );
    }

    #[test]
    fn key_partitioner_falls_back_to_random_and_handles_unavailable() {
        let partitioner = KeyPartitioner;
        // No key (None or empty) → random among available; here only 2 is.
        for _ in 0..100 {
            assert_eq!(partitioner.partition("topic", None, 4, |i| i == 2), 2);
            assert_eq!(partitioner.partition("topic", Some(b""), 4, |i| i == 2), 2);
        }
        // No available partition, or no partitions → PARTITION_UA.
        assert_eq!(
            partitioner.partition("topic", Some(b"k"), 4, |_| false),
            PARTITION_UA
        );
        assert_eq!(
            partitioner.partition("topic", None, 0, |_| false),
            PARTITION_UA
        );
    }
}
