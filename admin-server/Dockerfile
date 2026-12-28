# syntax=docker/dockerfile:1@sha256:572cebbc2b15e6f84c077742952674889cb63cd5e9b80abdffcbe587b6f19183
FROM rust:1-alpine@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33 AS toolchain

# musl-dev and openssl-dev are required to compile SQL/HTTPS clients in Rust
RUN apk add --no-cache musl-dev pkgconfig openssl-dev

WORKDIR /usr/src/app

# ==============================================================================
# DEV ONLY: used by "make dev" (docker-compose.dev.yml), never by "make build"
# ==============================================================================
FROM toolchain AS dev

RUN apk add --no-cache curl mold watchexec

# mold: a faster linker, a rebuild takes 2 to 5 seconds instead of 9
ENV RUSTFLAGS="-C link-arg=-fuse-ld=mold"

# the sources are mounted read-only: the compiled files go elsewhere
ENV CARGO_TARGET_DIR=/target

# at each saved file: stop the server, build (debug), start it again.
# migrations/ is not watched: saving one half-written would apply it to the database
CMD ["watchexec", "--restart", "--watch", "src", "--watch", "Cargo.toml", "--watch", "Cargo.lock", "--", "cargo", "run", "--locked"]

# ==============================================================================
# STEP 1: Build
# ==============================================================================
# Works for any Cargo layout (single crate or workspace, any depth of members):
# the whole context is copied and built, then the binary BIN_NAME is shipped.
FROM toolchain AS builder

# Name of the binary to ship (the 'name' of the package in Cargo.toml).
ARG BIN_NAME="admin-server"

COPY . .

# --- Dependency caching ---
# BuildKit cache mounts keep the cargo registry and the target/ directory between
# builds, so only changed crates are recompiled. No dummy main.rs needed, so it
# does not depend on where the sources live.
RUN --mount=type=cache,id=admin-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=admin-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=admin-target,target=/usr/src/app/target \
    set -eu; \
    cargo build --release --locked; \
    bin="target/release/$BIN_NAME"; \
    if [ ! -f "$bin" ]; then \
        echo "ERROR: binary '$BIN_NAME' not found in target/release" >&2; \
        exit 1; \
    fi; \
    cp "$bin" /usr/local/bin/app

# ==============================================================================
# STEP 2: Runtime image
# ==============================================================================
FROM alpine:3.20@sha256:d9e853e87e55526f6b2917df91a2115c36dd7c696a35be12163d44e6e2a4b6bc

# curl for the healthcheck, ca-certificates for calling external APIs (42 OAuth, external LLM)
RUN apk add --no-cache curl ca-certificates libgcc

# Security: create a non-root user to run the server
RUN adduser -D -u 10001 adminuser

WORKDIR /app

# Copy only the compiled executable from step 1, owned by our restricted user
COPY --from=builder --chown=adminuser:adminuser /usr/local/bin/app /app/server

USER adminuser

# Provided by docker-compose (build.args, from .env)
ARG ADMIN_SERVER_PORT
EXPOSE ${ADMIN_SERVER_PORT}

CMD ["/app/server"]
