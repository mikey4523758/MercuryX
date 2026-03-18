use chrono::{DateTime, Utc};

/// Represents an event envelope for persisting events in the database.
#[derive(Debug)]
pub struct EventEnvelope {
    /// The sequence ID of the event, used for ordering.
    pub sequence_id: i64,
    /// The type of the event (e.g., "OrderSubmitted").
    pub event_type: String,
    /// The serialized payload of the event.
    pub payload: serde_json::Value,
    /// The timestamp when the event was created.
    pub created_at: DateTime<Utc>,
}