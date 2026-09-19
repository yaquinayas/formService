# syntax=docker/dockerfile:1.7
FROM rust:1.88.0-slim-bookworm AS build
ARG TARGETARCH
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev build-essential \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app/formservice_CA
COPY --from=common /Cargo.toml /app/common/Cargo.toml
COPY --from=common /src /app/common/src
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && printf 'fn main() {}\n' > src/main.rs && \
    cargo build --release --locked && rm -rf src
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=secret,id=database_url,required=true \
    echo "Building for ${TARGETARCH}: $(rustc -vV | sed -n 's/^host: //p')" && \
    DATABASE_URL="$(cat /run/secrets/database_url)" cargo build --release --locked

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/formservice_CA/target/release/formservice_CA /usr/local/bin/formservice_CA
ENV PORT=8080
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/formservice_CA"]
