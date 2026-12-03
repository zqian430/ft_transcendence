FROM rust:1-alpine@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33 AS builder

RUN apk add --no-cache musl-dev pkgconfig openssl-dev

WORKDIR /usr/src/app

ARG BIN_NAME="game-front"

COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/usr/src/app/target \
    set -eu; \
    cargo build --release --locked; \
    bin="target/release/$BIN_NAME"; \
    if [ ! -f "$bin" ]; then \
        echo "ERROR: binary '$BIN_NAME' not found in target/release" >&2; \
        exit 1; \
    fi; \
    cp "$bin" /usr/local/bin/app

FROM alpine:3.20@sha256:d9e853e87e55526f6b2917df91a2115c36dd7c696a35be12163d44e6e2a4b6bc

RUN apk add --no-cache curl ca-certificates libgcc



