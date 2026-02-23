use crate::proto::EventSummary;
use crate::RawEvent;
use blake3::Hasher;
use std::collections::HashMap;
use tokio::time::{interval, Duration, Instant};
use tracing::{debug, trace};

/// Window-based event aggregator
/// Groups events by (identity_hash, event_type) over time windows
pub struct WindowAggregator {
    window_seconds: u64,
    max_events: usize,
    current_window: Window,
    event_type_map: HashMap<String, u32>,
    next_type_id: u32,
}

struct Window {
    start: Instant,
    buffers: HashMap<(IdentityHash, u32), EventBuffer>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct IdentityHash([u8; 16]);

struct EventBuffer {
    identity_hash: IdentityHash,
    event_type_id: u32,
    count: u32,
    severities: HashMap<u32, u32>, // severity_level -> count
    samples: Vec<RawEvent>,
}

impl WindowAggregator {
    pub fn new(window_seconds: u64, max_events: usize) -> Self {
        Self {
            window_seconds,
            max_events,
            current_window: Window::new(),
            event_type_map: HashMap::new(),
            next_type_id: 1,
        }
    }
    
    /// Add event to current window
    /// Returns Some(summary) if window was flushed
    pub fn add_event(&mut self, event: RawEvent) -> Option<EventSummary> {
        let now = Instant::now();
        
        // Check if window expired
        if self.current_window.is_expired(now, self.window_seconds) 
            || self.current_window.total_events() >= self.max_events {
            return self.flush_window(now);
        }
        
        // Hash identity
        let identity_hash = hash_identity(&event.identity);
        
        // Get or create event type ID
        let event_type_id = self.get_or_create_type_id(&event.event_type);
        
        // Get severity as number
        let severity_num = severity_to_num(&event.severity);
        
        // Add to buffer
        let key = (identity_hash, event_type_id);
        let buffer = self.current_window.buffers.entry(key).or_insert_with(|| {
            EventBuffer::new(identity_hash, event_type_id)
        });
        
        buffer.count += 1;
        *buffer.severities.entry(severity_num).or_insert(0) += 1;
        
        // Store sample (limited)
        if buffer.samples.len() < 10 {
            buffer.samples.push(event);
        }
        
        trace!(
            "Added event to window: identity={:?}, type={}, count={}",
            identity_hash, event.event_type, buffer.count
        );
        
        None
    }
    
    fn get_or_create_type_id(&mut self, event_type: &str) -> u32 {
        if let Some(&id) = self.event_type_map.get(event_type) {
            id
        } else {
            let id = self.next_type_id;
            self.event_type_map.insert(event_type.to_string(), id);
            self.next_type_id += 1;
            id
        }
    }
    
    fn flush_window(&mut self, now: Instant) -> Option<EventSummary> {
        if self.current_window.buffers.is_empty() {
            self.current_window = Window::new_starting(now);
            return None;
        }
        
        // For MVP, return the first buffer as a summary
        // In production, would return multiple summaries
        let (_key, buffer) = self.current_window.buffers.iter().next()?;
        
        let summary = self.buffer_to_summary(buffer);
        
        // Reset window
        self.current_window = Window::new_starting(now);
        
        debug!("Flushed window with {} unique keys", self.current_window.buffers.len());
        
        Some(summary)
    }
    
    fn buffer_to_summary(&self, buffer: &EventBuffer) -> EventSummary {
        use crate::proto;
        
        let window_start = Instant::now() - Duration::from_secs(self.window_seconds);
        
        // Calculate baseline score
        let baseline_score = calculate_baseline_score(buffer.count, &buffer.severities);
        
        // Compress samples
        let samples_json = serde_json::to_vec(&buffer.samples).unwrap_or_default();
        let compressed_samples = zstd::encode_all(
            &samples_json[..],
            3 // compression level
        ).unwrap_or_default();
        
        proto::EventSummary {
            identity_hash: buffer.identity_hash.0.to_vec(),
            event_type_id: buffer.event_type_id,
            count: buffer.count,
            window_start: window_start.elapsed().as_secs(),
            window_end: Instant::now().elapsed().as_secs(),
            severity_dist: buffer.severities.clone(),
            baseline_score,
            compressed_samples,
            agent_id: "agent-local".to_string(), // TODO: from config
            agent_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

impl Window {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            buffers: HashMap::new(),
        }
    }
    
    fn new_starting(start: Instant) -> Self {
        Self {
            start,
            buffers: HashMap::new(),
        }
    }
    
    fn is_expired(&self, now: Instant, window_seconds: u64) -> bool {
        now.duration_since(self.start).as_secs() >= window_seconds
    }
    
    fn total_events(&self) -> usize {
        self.buffers.values().map(|b| b.count as usize).sum()
    }
}

impl EventBuffer {
    fn new(identity_hash: IdentityHash, event_type_id: u32) -> Self {
        Self {
            identity_hash,
            event_type_id,
            count: 0,
            severities: HashMap::new(),
            samples: Vec::new(),
        }
    }
}

fn hash_identity(identity: &str) -> IdentityHash {
    let mut hasher = Hasher::new();
    hasher.update(identity.as_bytes());
    let hash = hasher.finalize();
    let mut result = [0u8; 16];
    result.copy_from_slice(&hash.as_bytes()[..16]);
    IdentityHash(result)
}

fn severity_to_num(severity: &str) -> u32 {
    match severity.to_lowercase().as_str() {
        "critical" => 5,
        "high" => 4,
        "medium" => 3,
        "low" => 2,
        _ => 1, // info
    }
}

fn calculate_baseline_score(count: u32, severities: &HashMap<u32, u32>) -> f64 {
    let base_score = (count as f64 / 100.0).min(1.0) * 20.0;
    
    let severity_weight = severities.iter()
        .map(|(sev, cnt)| (*sev as f64) * (*cnt as f64) * 0.1)
        .sum::<f64>();
    
    (base_score + severity_weight).min(100.0)
}
