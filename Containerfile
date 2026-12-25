FROM docker.io/library/rust:1-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY bins/ bins/
RUN cargo build --locked --release -p goddess -p bishop -p gameserver

FROM docker.io/library/debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends liblua5.4-0 tini \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /build/target/release/goddess /build/target/release/bishop /build/target/release/gameserver /usr/local/bin/
COPY scripts/start-container.sh scripts/container-healthcheck.sh /usr/local/bin/
RUN chmod 755 /usr/local/bin/start-container.sh /usr/local/bin/container-healthcheck.sh
EXPOSE 5622 6666
ENTRYPOINT ["/usr/bin/tini", "--", "/usr/local/bin/start-container.sh"]
