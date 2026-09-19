FROM rust:1.88.0-slim-bookworm AS build
ARG TARGETARCH
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev build-essential \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app/formservice_CA
COPY docker/common/Cargo.toml /app/common/Cargo.toml
COPY docker/common/src /app/common/src
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && printf 'fn main() {}\n' > src/main.rs && \
    cargo build --release --locked && rm -rf src
COPY src ./src
COPY .sqlx ./.sqlx
RUN cargo clean --release -p formservice_CA && \
    echo "Building for ${TARGETARCH}: $(rustc -vV | sed -n 's/^host: //p')" && \
    SQLX_OFFLINE=true cargo build --release --locked

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/formservice_CA/target/release/formservice_CA /usr/local/bin/formservice_CA
ENV PORT=8080
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/formservice_CA"]
