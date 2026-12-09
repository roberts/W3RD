# syntax=docker/dockerfile:1

FROM node:24-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources/css ./resources/css
COPY resources/views ./resources/views
COPY public/favicon.ico ./public/favicon.ico
RUN npm run build

FROM rust:1.99-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 --shell /usr/sbin/nologin w3rd
WORKDIR /app
COPY --from=builder --chown=w3rd:w3rd /app/target/release/w3rd /app/w3rd
COPY --chown=w3rd:w3rd resources/views /app/resources/views
COPY --from=assets --chown=w3rd:w3rd /app/public/build /app/public/build
COPY --chown=w3rd:w3rd public/favicon.ico /app/public/favicon.ico
COPY container/entrypoint.sh /entrypoint.sh
RUN chmod 755 /entrypoint.sh \
    && mkdir -p storage/app/private storage/app/public storage/framework/cache storage/logs \
    && chown -R w3rd:w3rd /app/storage
USER w3rd
EXPOSE 8080
ENTRYPOINT ["/entrypoint.sh"]
