#!/bin/bash
set -e # Exit immediately if a command fails

echo "🚀 Starting MercuryX Exchange Environment..."

# 1. Create necessary directories
mkdir -p snapshots
mkdir -p data/postgres

# 2. Start PostgreSQL in the background
echo "📦 Starting Database..."
docker compose up -d postgres

# 3. Wait for Postgres to be ready
echo "⏳ Waiting for database to initialize..."
until docker exec mercuryx-db pg_isready -U user -d mercuryx; do
  sleep 1
done

# 4. Run database migrations (using sqlx-cli if installed, or direct psql)
echo "Schema: Creating 'events' table..."
docker exec -i mercuryx-db psql -U user -d mercuryx <<EOF
CREATE TABLE IF NOT EXISTS events (
    id BIGSERIAL PRIMARY KEY,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS idx_events_id ON events (id);
EOF
echo "🦀 Compiling and starting MercuryX API..."

# Set BOTH just to be absolutely certain
export DATABASE_URL="postgres://user:password@localhost:5432/mercuryx"
export MERCURY_DATABASE_URL=$DATABASE_URL

# Run it
cargo run --release --bin api