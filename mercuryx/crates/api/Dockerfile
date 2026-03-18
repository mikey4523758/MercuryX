# Stage 1: Compute recipes for dependency caching
FROM lukemathwalker/cargo-chef:latest-rust-1.75 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-json recipe.json

# Stage 2: Build the binary
FROM chef AS builder 
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this layer is cached unless Cargo.toml changes
RUN cargo chef cook --release --recipe-json recipe.json

# Copy source and build the actual application
COPY . .
RUN cargo build --release --bin api

# Stage 3: Final Runtime Image
FROM debian:bookworm-slim AS runtime
WORKDIR /app

# Install OpenSSL and CA certificates for PostgreSQL/TLS
RUN apt-get update && apt-get install -y \
    openssl \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy only the compiled binary from the builder stage
COPY --from=builder /app/target/release/api /usr/local/bin/mercuryx-api

# Set execution environment
ENV RUST_LOG=info
EXPOSE 3000

ENTRYPOINT ["/usr/local/bin/mercuryx-api"]