use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Error};
use matching_engine::engine::MatchingEngine;
use matching_engine::MarketEvent;
use log::{info, error};

pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, Error> {
        let pool = PgPoolOptions::new()
            .max_connections(20)
            .connect(database_url)
            .await
            .map_err(|e| {
                error!("Failed to connect to the database: {}", e);
                e
            })?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS events (
                id BIGSERIAL PRIMARY KEY,
                event_type TEXT NOT NULL,
                payload JSONB NOT NULL,
                created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&pool)
        .await
        .map_err(|e| {
            error!("Failed to ensure 'events' table exists: {}", e);
            e
        })?;

        info!("Database initialized successfully");
        Ok(Self { pool })
    }

    pub async fn append_event(&self, event: &MarketEvent) -> Result<i64, Error> {
        let event_type = match event {
            MarketEvent::OrderSubmitted(_) => "OrderSubmitted",
            MarketEvent::OrderCancelled { .. } => "OrderCancelled",
            MarketEvent::TradeExecuted(_) => "TradeExecuted",
        };

        let payload = serde_json::to_value(event).unwrap();

        let rec = sqlx::query!(
            "INSERT INTO events (event_type, payload) VALUES ($1, $2) RETURNING id",
            event_type,
            payload
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to append event to the database: {}", e);
            e
        })?;

        info!("Appended event with ID {}", rec.id);
        Ok(rec.id)
    }

    pub async fn load_events(&self, last_sequence: i64) -> Result<Vec<MarketEvent>, Error> {
        let rows = sqlx::query!(
            "SELECT payload FROM events WHERE id > $1 ORDER BY id ASC",
            last_sequence
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to load events from the database: {}", e);
            e
        })?;

        let events: Vec<MarketEvent> = rows
            .into_iter()
            .map(|r| serde_json::from_value(r.payload).unwrap())
            .collect();

        info!("Loaded {} events from the database", events.len());
        Ok(events)
    }

    pub async fn hydrate_engine(&self, engine: &mut MatchingEngine, last_sequence: i64) -> anyhow::Result<()> {
        let events = self.load_events(last_sequence).await?;
        for event in events {
            engine.process_event(event); // This now exists!
        }
        Ok(())
    }
}