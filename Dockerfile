# syntax=docker/dockerfile:1.7
FROM rust:1.88-bookworm AS build
ARG TARGETARCH
WORKDIR /build/formservice_CA
COPY --from=common /Cargo.toml /build/common/Cargo.toml
COPY --from=common /src /build/common/src
COPY Cargo.toml Cargo.lock ./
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
COPY --from=build /build/formservice_CA/target/release/formservice_CA /usr/local/bin/formservice_CA
ENV PORT=8081 JWT_PUBLIC_PEM_PATH=./keys/public.pem
USER 65532:65532
EXPOSE 8081
ENTRYPOINT ["/usr/local/bin/formservice_CA"]
