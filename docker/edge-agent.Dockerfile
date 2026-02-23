# Build stage
FROM rust:1.75-slim-bookworm as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

# Copy shared proto
COPY shared/proto ./shared/proto

# Copy edge-agent source
COPY edge-agent/Cargo.toml edge-agent/Cargo.lock ./
COPY edge-agent/build.rs ./

# Create dummy src
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Copy actual source
COPY edge-agent/src ./src

# Build
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    wget \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN useradd -m -u 1000 appuser

# Copy binary
COPY --from=builder /app/target/release/edgeai-agent /app/edgeai-agent

# Create buffer directory
RUN mkdir -p /var/lib/edgeai && chown -R appuser:appuser /var/lib/edgeai

USER appuser

EXPOSE 8080

# Default to showing help
ENTRYPOINT ["./edgeai-agent"]
CMD ["--help"]
