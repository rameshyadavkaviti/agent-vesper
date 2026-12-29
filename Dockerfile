FROM node:22.12.0-bookworm-slim AS signer-deps
WORKDIR /signer
COPY signer/package.json signer/package-lock.json ./
RUN npm ci --omit=dev
COPY signer/index.mjs ./index.mjs

FROM rust:slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bin vesper-runtime --bin arbitrage_worker

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates gosu libstdc++6 libgcc-s1 libatomic1 && rm -rf /var/lib/apt/lists/*
RUN groupadd --system vesper-signer \
    && useradd --system --uid 10002 --gid vesper-signer --no-create-home --shell /usr/sbin/nologin vesper-signer \
    && useradd --system --uid 10001 --create-home vesper \
    && usermod -a -G vesper-signer vesper \
    && mkdir -p /data/signer /run/vesper-signer \
    && chown -R vesper:vesper /data \
    && chown -R vesper-signer:vesper-signer /data/signer /run/vesper-signer \
    && chmod 0770 /data/signer /run/vesper-signer
COPY --from=builder /app/target/release/vesper-runtime /usr/local/bin/vesper-runtime
COPY --from=builder /app/target/release/arbitrage_worker /usr/local/bin/arbitrage_worker
COPY --from=signer-deps /usr/local/bin/node /usr/local/bin/node
COPY --from=signer-deps /signer /opt/vesper-signer
RUN chown -R vesper-signer:vesper-signer /opt/vesper-signer
COPY docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
RUN chmod 0755 /usr/local/bin/docker-entrypoint.sh
ENV PORT=8080 VESPER_DATA_DIR=/data RUST_LOG=info VESPER_SIGNER_SOCKET=/run/vesper-signer/signer.sock
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/docker-entrypoint.sh"]
CMD ["vesper-runtime"]
