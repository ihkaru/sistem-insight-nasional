# Architecture Decision Records (ADR)

Direktori ini menyimpan catatan keputusan arsitektur ringkas (1 halaman per keputusan) untuk mencegah *intent debt* dan memastikan penerus maupun Coding Agent memahami **mengapa** keputusan besar diambil, alternatif apa yang ditolak, dan syarat apa yang dapat mengubah keputusan tersebut.

| ID | Tanggal | Status | Keputusan |
|---|---|---|---|
| [`ADR-0001`](ADR-0001-arsitektur-bertingkat-calm-l1-l2.md) | `2026-12-05` | Diterima | Arsitektur To-Be FINOS CALM bertingkat **L1 Context ($\le 12$ node) + 4 Subsistem L2** via `detailed-architecture` & `calm timeline` |
| [`ADR-0002`](ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md) | `2026-12-05` | Diterima | Strukturisasi roadmap ke `docs/roadmap/roadmap.json` (`human_only` / `agent_only` / `hybrid`) dan spesifikasi *Agent-Ready CLI* (`sin`) |
| [`ADR-0003`](ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md) | `2026-12-05` | Diterima | Arsitektur Rust 3-crate (`sin-core`, `sin-cli`, `sin-server` berbasis `laravel/rust-framework`) agar CLI & backend berbagi inti tanpa kopling ke beta framework |
| [`ADR-0004`](ADR-0004-database-sentral-sdmx-gsbpm-provenance-dan-worker.md) | `2026-12-05` | Diterima | Database sentral Unified Multi-Model PostgreSQL 16 v2 (SDMX+ bitemporal JSONB/GIN + RSE/CI, `geo_units`, dokumen full-text `tsvector`, graf `entity_links`, validasi GSBPM/EPSS, PROV-O, worker/scheduler `laravel-rust`, Coolify) |
| [`ADR-0005`](ADR-0005-ingesti-heterogen-hybrid-coding-agent-dan-yurisdiksi-satker.md) | `2026-12-05` | Diterima | Pola ingesti heterogen 4-tier (cursor/ETag/content-hash/event), hibrida deterministik + coding agent (`ai.dvlpid.my.id`), & pemisahan `DATA_PROVIDER` vs `REF_AREA` (`authority_jurisdictions` bitemporal untuk pemekaran/multi-wilayah satker) |
| [`ADR-0006`](ADR-0006-autentikasi-developer-portal-siklus-api-key-dan-konsol-admin.md) | `2026-12-19` | Diterima | Sistem autentikasi *end-to-end* (Argon2id, sesi server-side + CSRF, API key v2 ber-checksum CRC32, rotasi *grace period*, IP allowlist, tiket insiden, audit log imutabel, portal `/akun`, konsol `/admin/akses`, & CLI `sin auth`) |
