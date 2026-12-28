# Images of "make dev" only (docker-compose.dev.yml), never used by "make build".
# They hold the tools, not the code: the sources are mounted by docker-compose.dev.yml

# ------------------------------------------------------------------------------
# rust: admin-server, game-server and game-front
# ------------------------------------------------------------------------------
# same Rust version as the release Dockerfiles, but on Debian: on Alpine, the compiler itself
# is more than twice as slow
FROM rust:1.100.0-slim-trixie@sha256:24516ae4487ab804e3db145c93f7240e58e225587ab9b7c62ea31a218727bf67 AS rust

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl mold xz-utils \
 && rm -rf /var/lib/apt/lists/* \
 && rustup target add wasm32-unknown-unknown

# watchexec runs a command again at each saved file (prebuilt, pinned + verified)
ARG WATCHEXEC_VERSION=2.3.2
ARG WATCHEXEC_SHA256=2e72e56f722212558ce53d71c13d069f469c8113396da09d8ebf122ce6a655a5
RUN curl -fsSL -o /tmp/watchexec.tar.xz \
      "https://github.com/watchexec/watchexec/releases/download/v${WATCHEXEC_VERSION}/watchexec-${WATCHEXEC_VERSION}-x86_64-unknown-linux-musl.tar.xz" \
 && echo "${WATCHEXEC_SHA256}  /tmp/watchexec.tar.xz" | sha256sum -c - \
 && tar -xJf /tmp/watchexec.tar.xz -C /usr/local/bin --strip-components=1 --wildcards '*/watchexec' \
 && rm /tmp/watchexec.tar.xz

# trunk builds game-front: same version as nginx/Dockerfile
ARG TRUNK_VERSION=0.22.2
ARG TRUNK_SHA256=4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b
RUN curl -fsSL -o /tmp/trunk.tar.gz \
      "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz" \
 && echo "${TRUNK_SHA256}  /tmp/trunk.tar.gz" | sha256sum -c - \
 && tar -xzf /tmp/trunk.tar.gz -C /usr/local/bin trunk \
 && rm /tmp/trunk.tar.gz

# mold: a faster linker, for the two servers only (it cannot link the wasm of game-front)
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=mold"

# the sources are mounted read-only: the compiled files go in a volume
ENV CARGO_TARGET_DIR=/target

# ------------------------------------------------------------------------------
# nginx: same configuration as the release, but the pages come from a volume
# ------------------------------------------------------------------------------
# same nginx image as nginx/Dockerfile
FROM nginx:1.27-alpine@sha256:65645c7bb6a0661892a8b03b89d0743208a18dd2f3f17a54ef4b76fb8e2f2a10 AS nginx

RUN apk add --no-cache openssl curl && mkdir -p /etc/nginx/ssl \
 && rm -f /etc/nginx/conf.d/default.conf

COPY --chmod=755 nginx/tools/generate-ssl.sh /docker-entrypoint.d/10-generate-ssl.sh
COPY nginx/conf/nginx.conf.template /etc/nginx/templates/transcendence.conf.template
