FROM rust:slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
RUN useradd --system --uid 10001 --create-home vesper && mkdir -p /data && chown -R vesper:vesper /data
COPY --from=builder /app/target/release/vesper-runtime /usr/local/bin/vesper-runtime
ENV PORT=8080 VESPER_DATA_DIR=/data RUST_LOG=info
USER vesper
EXPOSE 8080
CMD ["vesper-runtime"]
