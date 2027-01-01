FROM rust:1-alpine@sha256:8d0e82abfdf9a38071e07cabc5afba4ddbe077631a80e4e742a760c38beadc33 AS game-front-builder

# trunk: prebuilt binary from the official GitHub release (no compile, pinned + verified)
ARG TRUNK_VERSION=0.22.2
ARG TRUNK_SHA256=4a90216d93c553f3d8b7401fce0dee588e0fb1eb1c6a379ebac81fabe820f25b

RUN apk add --no-cache musl-dev pkgconfig openssl-dev \
 && rustup target add wasm32-unknown-unknown

RUN wget -q -O /tmp/trunk.tar.gz \
      "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz" \
 && echo "${TRUNK_SHA256}  /tmp/trunk.tar.gz" | sha256sum -c - \
 && tar -xzf /tmp/trunk.tar.gz -C /usr/local/bin trunk \
 && rm /tmp/trunk.tar.gz \
 && trunk --version

WORKDIR /src

# game-front depends on ../game-server/protocol, which is /game-server/protocol from /src
COPY game-server/protocol/ /game-server/protocol/

# only what the wasm needs: a changed asset must not rebuild it (wasm-opt takes minutes)
COPY game-front/Cargo.toml game-front/Cargo.lock game-front/index.html ./
COPY game-front/src/ ./src/

# index.html asks trunk to copy assets/: an empty folder here, the real one is added below
RUN mkdir assets

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    --mount=type=cache,target=/root/.cache/trunk \
    trunk build --release --dist /dist

# compress once at build time: nginx then sends the ready-made .gz (gzip_static)
RUN find /dist -type f \( -name '*.wasm' -o -name '*.js' \) -exec gzip -9 -k {} +

FROM node:26-alpine@sha256:df75aada7d777a1df91caffb68473c444bd6c9704280d878e6d66b4f638a58d3 AS web-front-builder

WORKDIR /src

# dependencies first: this layer stays cached until package*.json change
COPY web-front/package.json web-front/package-lock.json ./
RUN npm ci

COPY web-front/ ./
RUN npm run build -- --outDir /dist

# compress once at build time, like the game (gzip_static)
RUN find /dist -type f \( -name '*.js' -o -name '*.css' -o -name '*.html' -o -name '*.svg' \) -exec gzip -9 -k {} +

FROM nginx:1.27-alpine@sha256:65645c7bb6a0661892a8b03b89d0743208a18dd2f3f17a54ef4b76fb8e2f2a10

RUN apk update && apk add --no-cache openssl curl

RUN mkdir -p /etc/nginx/ssl /usr/share/nginx/html

RUN rm -f /etc/nginx/conf.d/default.conf

COPY --from=game-front-builder /dist /usr/share/nginx/html

COPY game-front/assets/ /usr/share/nginx/html/assets/
RUN find /usr/share/nginx/html/assets -type f -name '*.gltf' -exec gzip -9 -k {} +

COPY --from=web-front-builder /dist /usr/share/nginx/html/web

COPY nginx/tools/generate-ssl.sh /docker-entrypoint.d/10-generate-ssl.sh
RUN chmod +x /docker-entrypoint.d/10-generate-ssl.sh

COPY nginx/conf/nginx.conf.template /etc/nginx/templates/transcendence.conf.template

EXPOSE ${NGINX_HTTPS_PORT}

CMD ["nginx", "-g", "daemon off;"]
