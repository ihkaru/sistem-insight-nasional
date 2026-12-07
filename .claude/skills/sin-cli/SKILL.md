---
name: sin-cli
description: Use when operating the `sin` Rust CLI or `sin-server` API for Sistem Insight Nasional — splitting roadmap todos (human_only, agent_only, hybrid), running dry-run or live multi-format data ingestion into PostgreSQL 16 JSONB, querying SDMX+ observations paired with expert context and dynamic `--dim` filters, tracing W3C PROV-O provenance back to data collectors, or auditing GSBPM/EPSS quality metrics.
license: MIT
compatibility: Requires Rust (>=1.99) or compiled `sin` binary. Supports Remote API mode (`--base-url` + `--api-key` via `sin config set`, no direct DB port needed) and Direct PostgreSQL 16 mode (`DATABASE_URL`); `todo` (local), `schema`, and `ingest --dry-run` run 100% offline.
metadata:
  standard: "agentskills.io/v1"
  version: "1.0.0"
  author: "sistem-insight-nasional"
  domain: "official-statistics-sdi-mempawah"
---

# `sin` Agent-Ready CLI Skill

Gunakan skill ini saat manusia atau Coding Agent perlu berinteraksi secara deterministik dengan **Sistem Insight Nasional** (roadmap terstruktur, database sentral PostgreSQL 16 `JSONB`, pelacakan asal-usul data, dan monitoring mutu GSBPM/EPSS).

> **Kompas Tujuan:** Seluruh kueri dan insight diarahkan agar program dan anggaran pemerintah daerah benar-benar terasa di **kesejahteraan masyarakat tingkat mikro**. Angka makro dan skor EPSS/TPSS adalah cermin serta efek samping terukur, bukan tujuan akhir.

## Aturan Wajib bagi Coding Agent

1. **Selalu pakai `--json` dan `--fields` untuk hemat token** — `sin` otomatis mengeluarkan JSON saat stdout di-pipe, tetapi tetap eksplisitkan `--json` dan batasi kolom dengan `--fields` pada `todo`.
2. **Selalu mulai dengan `--dry-run` sebelum menulis ke PostgreSQL** — pastikan jumlah observasi, aturan validasi GSBPM, dan pagar privasi (`EA-02`, nol BNBA/PII/rahasia) lolos terlebih dahulu.
3. **Verifikasi silsilah (`sin trace`) dan konteks pakar sebelum membuat narasi** — dilarang mengutip angka dari database tanpa memeriksa `expert_contexts` dan `validation_checks` yang melekat padanya (`EA-04`).
4. **Patuhi *semantic exit codes*** — jangan ulangi perintah membabi buta bila menerima exit code `3` (blokir privasi/kebijakan) atau `2` (error validasi argumen).

## Alur Kerja Utama

### 0. Atur Koneksi Server (`base_url` & `api_key`) — Disarankan untuk Coolify / Tim Diskominfo
```bash
# Simpan base_url dan api_key ke ~/.config/sin/config.json (izin 0600, di luar repo Git!)
echo "$SIN_API_KEY" | sin config set --base-url https://sin-api.example.go.id --api-key-stdin --json

# Cek konfigurasi aktif (API key selalu disamarkan) & uji koneksi ke server
sin config show --json
sin config ping --json

# Override per perintah atau paksa mode lokal sementara dengan `--local`
sin --base-url http://127.0.0.1:8000 --api-key "$SIN_API_KEY" query --area 6104 --json
sin --local todo --executor agent --ready --json
```

### 1. Cek Daftar Kerja Terpilah (`human_only` / `agent_only` / `hybrid`) — *Offline atau Remote*
```bash
# Tugas siap jalan yang hanya bisa dikerjakan manusia (koordinasi, wawancara, keputusan)
sin todo --executor human --ready --fields id,title,priority_tier,human_roles --json

# Tugas siap jalan yang dapat langsung dieksekusi Coding Agent
sin todo --executor agent --ready --fields id,title,priority_tier,next_actions --json

# Tugas kolaborasi manusia + agen (mis. Coolify deploy, Hub-and-Spoke Diskominfo, pilot OPD)
sin todo --executor hybrid --ready --fields id,title,priority_tier,next_actions --json
```
*(Bila binary `sin` belum ada di `PATH`, gunakan `cargo run -q -p sin-cli -- ...`.)*

### 2. Ingest Sumber Data ke PostgreSQL 16 (`--dry-run` dulu, lalu live)
```bash
# Uji parser & cek privasi offline (tanpa PostgreSQL)
sin ingest snapshot --dry-run --json
sin ingest docs --dry-run --json
sin ingest file <path> --activity <id> --collector <entity_id> --tier opd --dry-run --json

# Tulis ke PostgreSQL 16 (membutuhkan DATABASE_URL=postgres://...)
sin ingest snapshot --json
sin ingest docs --json
sin ingest dssd --json
sin ingest youtube "https://www.youtube.com/live/qtN657kyp-s" --json

# Cek kelengkapan semua tahun/periode & mekanisme `last_update` per sumber
sin sources completeness
sin sources status --json
sin sources check --family all --json

# Sinkronisasi hulu live inkremental (SEMUA tahun tersedia selama ada, skip yg `last_update` tidak berubah!)
sin sync bps --scope strategic --all-years --json
sin sync bps --scope 6104 --all-years --json
sin sync djpk --all-years --json
sin sync ckan --mode all --json
sin sync ckan-kalbar --limit 25 --json
sin doctor --fix --strict --json
```
Untuk panduan lengkap membangun/menjalankan ingestor lintas format (PDF, Excel, CSV, API, GeoJSON, SDMX) dari level desa hingga nasional, aktifkan juga skill **`data-ingestor`**.

### 3. Kueri Observasi SDMX+ Fleksibel (`JSONB @>`, Bitemporal `--as-of`, & Konteks Pakar)
```bash
# Filter standar + dimensi JSONB (`--dim`) + faset kanonis SDMX (`--facet`) + kualitas data
sin query --indicator bps.tpt --area 6104 --dim source_channel=webapi_bps --json
sin query --area 6104 --period "2026 Triwulan I" --facet price_basis=ADHK --facet frequency=quarterly --json
sin query --indicator bps.6100.v457 --area 6104 --exclude-flagged --json
sin query --flag cross_source_concept_discrepancy --area 6104 --json
sin anomalies --area 6104 --limit 30 --json
sin query --tier desa --dim-json '{"komoditas":"Padi"}' --json

# Time-travel bitemporal (angka yang berlaku pada tanggal rapat tertentu) & riwayat revisi
sin query --indicator bps.miskin --area 6104 --as-of 2026-12-01T00:00:00Z --json
sin query --indicator bps.miskin --area 6104 --include-history --json
```

### 4. Pencarian Full-Text Dokumen, Graf Relasi, & Hierarki Wilayah
```bash
# Full-Text Search (tsvector GIN) atas PDF Perda/SK/dosier + konteks pakar
sin search "produktivitas padi Mempawah" --json

# Graf relasi lintas entitas (Subkegiatan APBD <-> Indikator RPJMD <-> OPD <-> Desa <-> EPSS)
sin graph query --node geo:geo-6104 --json
sin graph link --from subkegiatan:2.09.01 --relation funds_indicator --to indicator:bps.miskin --source-ref "docs/references/03-kabupaten-kota/61.02-mempawah/rpjmd-2025-2029.pdf" --json

# Hierarki wilayah temporal (9 kecamatan & 67 desa Wilkerstat 2026_1)
sin geo list --parent geo-6104 --tier kecamatan --json
```

### 5. Lacak Asal-Usul Data Sampai Pengumpul Data (W3C PROV-O)
```bash
sin trace <obs_id> --json
```

### 6. Audit Cepat Keragaman Data & Monitor Kualitas GSBPM/EPSS
```bash
# Audit keragaman data (RPJMD, 23 OPD, DSSD, 67 Desa, sumber multimodal) untuk melihat apa yang belum maksimal
sin diversity
sin diversity --focus dssd --json
sin diversity --with-db --json

# Monitor kualitas proses bisnis GSBPM & kode EPSS
sin quality --json
sin quality --collector kab-6102-bps --epss 20302 --json

# Kesehatan database persisten PostgreSQL 16 & 16-point sanity check (NO DUMMY, provenans sumber 100%, EA-02, bitemporal, portabilitas, watermarks)
sin db health
sin db sanity --strict --json
sin db tables --limit 3

# Audit deterministik 29-poin Agent-Readiness + Forensik Eurostat Level 0-4 & IMF DQAF (`DOC-01..DOC-29`) + Shift-Left Ingest Guard & auto-fix idempoten
sin doctor --strict --json
sin doctor --fix --strict --json
```

### 7. Introspeksi Skema JSON (*Offline*)
```bash
sin schema todo
sin schema diversity
sin schema db
sin schema doctor
sin schema doctor-fix
sin schema sources
sin schema query
sin schema search
sin schema graph
```

## Referensi Tambahan (*Load on Demand*)
- Rincian seluruh flag CLI, endpoint REST API `sin-server` (`laravel-rust`), worker/scheduler, dan tabel *exit codes*: baca [`references/cli-reference.md`](references/cli-reference.md).
- Skema 17 tabel PostgreSQL 16 v2.2 (`JSONB` + GIN index, `authority_jurisdictions`, `source_watermarks`, bitemporal, FTS, graf) dan relasi W3C PROV-O: baca [`references/postgres-schema.md`](references/postgres-schema.md).
