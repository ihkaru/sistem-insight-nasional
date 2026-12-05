# syntax=docker/dockerfile:1.7
# Multi-stage Dockerfile for Sistem Insight Nasional (Coolify / ThinkStation ready)
# Compiles both `sin-server` (Laravel Rust API + Queue Worker + Scheduler) and `sin` (Agent-Ready CLI).

FROM rust:1-slim-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Copy workspace manifests first for dependency layer caching
COPY Cargo.toml Cargo.lock* ./
COPY crates/sin-core/Cargo.toml crates/sin-core/Cargo.toml
COPY crates/sin-cli/Cargo.toml crates/sin-cli/Cargo.toml
COPY crates/sin-server/Cargo.toml crates/sin-server/Cargo.toml
COPY crates/sin-server/build.rs crates/sin-server/build.rs

# Copy full Rust workspace source
COPY crates/ crates/

# Build both release binaries in one pass
RUN cargo build --release --bin sin-server --bin sin

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 --shell /bin/bash sin \
    && mkdir -p /app /data/bronze /app/storage/logs /app/storage/framework/sessions \
    && chown -R sin:sin /app /data

WORKDIR /app

# Binaries: HTTP API + Queue Worker + Scheduler (`sin-server`) and Agent-Ready CLI (`sin`)
COPY --from=builder /build/target/release/sin-server /usr/local/bin/sin-server
COPY --from=builder /build/target/release/sin /usr/local/bin/sin

# Read-only governance, Wilkerstat geo hierarchy, BPS 2026 strategic, DJPK fiscal & public snapshot data needed by runtime endpoints and scheduled sync
COPY --chown=sin:sin docs/roadmap/roadmap.json /app/docs/roadmap/roadmap.json
COPY --chown=sin:sin docs/references/00-index/actor-registry.json /app/docs/references/00-index/actor-registry.json
COPY --chown=sin:sin docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json /app/docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json
COPY --chown=sin:sin docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6100.json /app/docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6100.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-6-opd-prioritas.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-6-opd-prioritas.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json /app/docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json /app/docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json /app/docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv /app/docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv
COPY --chown=sin:sin docs/references/01-nasional/transkrip-video/ /app/docs/references/01-nasional/transkrip-video/
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/

USER sin

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    QUEUE_CONNECTION=database \
    SIN_REPO_ROOT=/app \
    SIN_BRONZE_DIR=/data/bronze \
    TZ=Asia/Pontianak

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

CMD ["/usr/local/bin/sin-server"]
