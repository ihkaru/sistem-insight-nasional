# syntax=docker/dockerfile:1.7
# Multi-stage Dockerfile for Sistem Insight Nasional (Coolify / ThinkStation ready)
# Compiles Svelte 5 + Inertia.js assets (`frontend`), `sin-server` (Laravel Rust), and `sin` CLI.

FROM oven/bun:1-slim AS frontend

WORKDIR /build

COPY package.json bun.lock vite.config.ts ./
COPY crates/sin-server/resources/ crates/sin-server/resources/

RUN --mount=type=cache,target=/root/.bun/install/cache \
    bun install --frozen-lockfile \
    && bun run web:build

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

# Build both release binaries with persistent BuildKit cargo registry & target cache (cuts incremental Coolify autodeploys from ~10m to ~35s)
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target \
    cargo build --release --bin sin-server --bin sin \
    && cp /build/target/release/sin-server /usr/local/bin/sin-server-built \
    && cp /build/target/release/sin /usr/local/bin/sin-built

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 --shell /bin/bash sin \
    && mkdir -p /app /data/bronze /app/storage/logs /app/storage/framework/sessions \
    && chown -R sin:sin /app /data

WORKDIR /app

# Binaries: HTTP API + Queue Worker + Scheduler (`sin-server`) and Agent-Ready CLI (`sin`)
COPY --from=builder /usr/local/bin/sin-server-built /usr/local/bin/sin-server
COPY --from=builder /usr/local/bin/sin-built /usr/local/bin/sin
COPY --from=frontend --chown=sin:sin /build/crates/sin-server/public/build /app/public/build

# Read-only governance, Wilkerstat geo hierarchy, BPS 2026 strategic, DJPK fiscal & public snapshot data needed by runtime endpoints and scheduled sync
COPY --chown=sin:sin docs/roadmap/roadmap.json /app/docs/roadmap/roadmap.json
COPY --chown=sin:sin docs/references/00-index/actor-registry.json /app/docs/references/00-index/actor-registry.json
COPY --chown=sin:sin docs/references/00-index/kalender-tenggat.json /app/docs/references/00-index/kalender-tenggat.json
COPY --chown=sin:sin docs/references/00-index/editorial-catalog.json /app/docs/references/00-index/editorial-catalog.json
COPY --chown=sin:sin docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json /app/docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6104.json
COPY --chown=sin:sin docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6100.json /app/docs/references/05-standar-teknis-interoperabilitas/webapi-bps-katalog-6100.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/
COPY --chown=sin:sin docs/references/01-nasional/snapshot-data/growth-quality-indonesia-mempawah.json /app/docs/references/01-nasional/snapshot-data/growth-quality-indonesia-mempawah.json
COPY --chown=sin:sin docs/references/01-nasional/snapshot-data/kualitas-pertumbuhan-indonesia-2020-2026.csv /app/docs/references/01-nasional/snapshot-data/kualitas-pertumbuhan-indonesia-2020-2026.csv
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/ekstraksi-publikasi-bps-mempawah-2024-2026.csv /app/docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/ekstraksi-publikasi-bps-mempawah-2024-2026.csv
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/ekstraksi-historis-kesejahteraan-mempawah-kalbar.csv /app/docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/ekstraksi-historis-kesejahteraan-mempawah-kalbar.csv
COPY --chown=sin:sin docs/references/02-provinsi/61-kalimantan-barat/ekstraksi-konteks-provinsi-bps-2024-2026.csv /app/docs/references/02-provinsi/61-kalimantan-barat/ekstraksi-konteks-provinsi-bps-2024-2026.csv
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/sp2kp-pasar-sebukit-rama-2024.csv /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/sp2kp-pasar-sebukit-rama-2024.csv
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/sp2kp-pasar-sebukit-rama-2025.csv /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/sp2kp-pasar-sebukit-rama-2025.csv
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/sp2kp-pasar-sebukit-rama-2026.csv /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/sp2kp-pasar-sebukit-rama-2026.csv
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-6-opd-prioritas.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-6-opd-prioritas.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json /app/docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json /app/docs/references/04-desa-kelurahan/61.02-mempawah/master-kode-wilayah-10digit.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json /app/docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json /app/docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.json
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv /app/docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/Final_Desa_202616104.geojson /app/docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/Final_Desa_202616104.geojson
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/Final_Kec_202616104.geojson /app/docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/Final_Kec_202616104.geojson
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/Final_SLS_202616104.geojson /app/docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/Final_SLS_202616104.geojson
COPY --chown=sin:sin architecture/ /app/architecture/
COPY --chown=sin:sin docs/architecture/ /app/docs/architecture/
COPY --chown=sin:sin docs/references/01-nasional/transkrip-video/ /app/docs/references/01-nasional/transkrip-video/
COPY --chown=sin:sin docs/references/01-nasional/regulasi/extracted/ /app/docs/references/01-nasional/regulasi/extracted/
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/UU-16-1997-Statistik.pdf /app/docs/references/01-nasional/regulasi/raw/UU-16-1997-Statistik.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/UU-27-2022-PDP.pdf /app/docs/references/01-nasional/regulasi/raw/UU-27-2022-PDP.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/Perpres-39-2019-Satu-Data-Indonesia.pdf /app/docs/references/01-nasional/regulasi/raw/Perpres-39-2019-Satu-Data-Indonesia.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/PP-13-2019-Laporan-dan-Evaluasi-Penyelenggaraan-Pemda.pdf /app/docs/references/01-nasional/regulasi/raw/PP-13-2019-Laporan-dan-Evaluasi-Penyelenggaraan-Pemda.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/Perban-BPS-3-2022-EPSS.pdf /app/docs/references/01-nasional/regulasi/raw/Perban-BPS-3-2022-EPSS.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/Permendagri-14-2026-Pedoman-RKPD-2027.pdf /app/docs/references/01-nasional/regulasi/raw/Permendagri-14-2026-Pedoman-RKPD-2027.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/Inpres-4-2025-DTSEN.pdf /app/docs/references/01-nasional/regulasi/raw/Inpres-4-2025-DTSEN.pdf
COPY --chown=sin:sin docs/references/01-nasional/regulasi/raw/Permendesa-PDT-11-2026-Rincian-Prioritas-Dana-Desa.pdf /app/docs/references/01-nasional/regulasi/raw/Permendesa-PDT-11-2026-Rincian-Prioritas-Dana-Desa.pdf
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/extracted/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/extracted/
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perda-Mempawah-3-2025-RPJMD-2025-2029.pdf /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perda-Mempawah-3-2025-RPJMD-2025-2029.pdf
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perbup-Mempawah-70-2020-Penyelenggara-SDI.pdf /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perbup-Mempawah-70-2020-Penyelenggara-SDI.pdf
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perbup-Mempawah-71-2020-Tata-Kelola-SDI.pdf /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/raw/Perbup-Mempawah-71-2020-Tata-Kelola-SDI.pdf
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/lintasan-26-target-rpjmd-dan-fiskal-mempawah.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-skema-bank-oneda-23-opd-mempawah.md
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.md /app/docs/references/04-desa-kelurahan/61.02-mempawah/profil-67-desa-dan-9-kecamatan-mempawah.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/paket-quick-win-2026/
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/ /app/docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-lokus-emas-bpkad.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-lokus-emas-bpkad.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-lokus-emas-dpmptsp.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-lokus-emas-dpmptsp.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-dinkes-rsud.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-dinkes-rsud.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-disperindagnaker-dinsos.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-disperindagnaker-dinsos.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-distan-dpupr-disperkimtan.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/paket-insight-pilot-distan-dpupr-disperkimtan.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/playbook-hub-and-spoke-bps-diskominfo.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/playbook-hub-and-spoke-bps-diskominfo.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md
COPY --chown=sin:sin docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/contoh-lembar-bahan-tpid-2026-12-04.md /app/docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/contoh-lembar-bahan-tpid-2026-12-04.md
COPY --chown=sin:sin docs/references/04-desa-kelurahan/61.02-mempawah/paket-insight-4-desa-cantik-mempawah.md /app/docs/references/04-desa-kelurahan/61.02-mempawah/paket-insight-4-desa-cantik-mempawah.md
COPY --chown=sin:sin prototype/deck-indikator-strategis/index.html /app/prototype/deck-indikator-strategis/index.html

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
