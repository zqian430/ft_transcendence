
# STEP 1: Build

FROM rust:1-alpine@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33 AS builder

# Install the system tools required to compile Rust crates on Alpine
RUN apk add --no-cache musl-dev pkgconfig openssl-dev

WORKDIR /usr/src/app

ARG BIN_NAME="game-server"

COPY . .

# cache cargo dependencies with Docker native BuildKit tool. cached in host pc
RUN --mount=type=cache,id=game-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=game-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=game-target,target=/usr/src/app/target \
    set -eu; \
    cargo build --release --locked; \
    bin="target/release/$BIN_NAME"; \
    if [ ! -f "$bin" ]; then \
        echo "ERROR: binary '$BIN_NAME' not found in target/release" >&2; \
        exit 1; \
    fi; \
    cp "$bin" /usr/local/bin/app

# STEP 2: Runtime image

FROM alpine:3.20@sha256:d9e853e87e55526f6b2917df91a2115c36dd7c696a35be12163d44e6e2a4b6bc

# Install curl (required for the Docker healthcheck) and certificates
RUN apk add --no-cache curl ca-certificates libgcc

# Security: create a non-root user to run the server
RUN adduser -D -u 10001 gameuser

WORKDIR /app

# Copy only the compiled executable from step 1, owned by our restricted user
COPY --from=builder --chown=gameuser:gameuser /usr/local/bin/app /app/server
COPY engine/cards.json /app/engine/cards.json
COPY engine/private_cards.json /app/engine/private_cards.json
COPY engine/passives_tree.json /app/engine/passives_tree.json

USER gameuser

ARG GAME_SERVER_PORT
EXPOSE ${GAME_SERVER_PORT}

CMD ["/app/server"]
