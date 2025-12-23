# Builder stage
FROM rust:1.83 AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim
WORKDIR /app
# Install ca-certificates and SSL libraries
RUN apt-get update && apt-get install -y ca-certificates libssl3 openssl && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/sky-watcher /app/sky-watcher

# Default environment variables (can be overridden)
ENV RUST_LOG=info
ENV REDIS_URL=redis://redis:6379
# Note: host.docker.internal is only for local dev. In prod, use actual redis host.

CMD ["./sky-watcher"]
