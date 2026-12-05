---
name: data-ingestor
description: Use when building, testing, or running a multi-format data ingestor (PDF + scanned-PDF OCR fallback, Markdown/Text, Excel .xlsx/.xls/.ods, CSV/TSV, REST/JSON/CKAN/WebAPI/SP2KP API, SDMX, GeoJSON) from village (desa) to national level into the Central PostgreSQL 16 Unified Multi-Model v2 (SDMX+ bitemporal, RSE/CI, geo_units, full-text tsvector, entity graph, GSBPM/Provenance) database using `sin-core`, `sin-cli`, or queued `sin-server` jobs.
license: MIT
compatibility: Requires Rust (>=1.99) workspace (`crates/sin-core`, `crates/sin-cli`, `crates/sin-server`) and PostgreSQL 16 (`DATABASE_URL`) for live persistence; `--dry-run` runs fully offline.
metadata:
  standard: "agentskills.io/v1"
  version: "1.0.0"
  author: "sistem-insight-nasional"
  domain: "official-statistics-sdi-mempawah"
---

# Data Ingestor Skill (*Code-as-Ingestor*, Desa → Nasional)

Gunakan skill ini setiap kali ada sumber data baru dari **6 tingkatan pemerintahan** (`desa`, `kecamatan`, `opd`, `kabkot`, `provinsi`, `nasional`) dalam format apa pun (dokumen PDF, Excel ber-header bertingkat, CSV, API REST/CKAN/WebAPI/SP2KP, SDMX, GeoJSON) yang perlu masuk ke database sentral PostgreSQL 16.

## 5 Prinsip Wajib

1. **Identitas Kanonis & Jejak *Bronze* (`EA-01`, `EA-06`):**
   - Setiap ingest wajib mencantumkan `--collector <entity_id>` resmi dari `docs/references/00-index/actor-registry.json` (contoh: `kab-6102-bps`, `kab-6102-bpkad`, `kab-6102-diskominfo`, `desa-6102-pemdes`) dan `--tier` yang akurat.
   - Berkas/payload asli otomatis dihitung *checksum* `SHA-256` sebelum satu pun observasi ditulis.
2. **Privasi Mutlak Tanpa Kompromi (`EA-02` / `RISK-05`):**
   - Dilarang keras memasukkan data mikro individu/usaha (BNBA/PII seperti `nik`, `no_kk`, `nama_kk`, `nama_usaha_bang`, `alamat_rinci`, atau identitas operator `creator`, `*_by_user`) maupun token rahasia ke Zona 2 PostgreSQL.
   - `assert_no_bnba_or_secret` otomatis memblokir dengan exit code `3` bila terdeteksi.
3. **Selalu Uji Offline dengan `--dry-run` Sebelum Menulis:**
   - Jalankan `sin ingest file|api|snapshot ... --dry-run --json` terlebih dahulu untuk memverifikasi jumlah baris ter-parse, baris tertolak, dan status cek validasi GSBPM.
4. **Catat Validasi Kualitas GSBPM & Kode EPSS:**
   - Anomali pada berkas sumber (typo header, format desimal campur, keterlambatan tahun rilis) jangan disembunyikan — catat ke `validation_checks` dengan fase GSBPM (`5.3 Review and Validate`, `6.2 Validate Outputs`) dan kode indikator EPSS terkait (`20201`, `20302`, `20501`, `20502`, `40103`) sebagai umpan balik perbaikan hulu OPD.
5. **Verifikasi Provenance End-to-End:**
   - Setelah ingest live ke PostgreSQL, wajib jalankan `sin trace <obs_id> --json` pada minimal satu sampel observasi dan `sin quality --collector <entity_id> --json`.

## Prosedur Standar Ingest Sumber Baru

```bash
# 1. Uji dry-run offline pada berkas sumber (CSV / Excel / PDF / JSON / GeoJSON)
sin ingest file <path_berkas> \
  --activity <activity_id> \
  --collector <entity_id_kanonis> \
  --tier <desa|kecamatan|opd|kabkot|provinsi|nasional> \
  --area <kode_wilayah_bps_atau_desa> \
  --prefix <awalan_indikator> \
  --unit <satuan> \
  --dry-run --json

# 2. Jika jumlah baris, dimensi, dan validasi sudah tepat, jalankan live ke PostgreSQL 16
sin ingest file <path_berkas> \
  --activity <activity_id> \
  --collector <entity_id_kanonis> \
  --tier <tier> --area <area> --prefix <prefix> --unit <unit> --json

# 3. Atau kirim ke background worker Coolify (`sin-server queue:work`)
curl -X POST http://127.0.0.1:8000/api/v1/ingest/dispatch \
  -H "Content-Type: application/json" \
  -d '{"kind":"api","source":"https://...","collector_entity_id":"kab-6102-diskominfo","tier":"opd","async_mode":true}'

# 4. Wajib verifikasi silsilah & kualitas
sin trace <obs_id_sampel> --json
sin quality --collector <entity_id_kanonis> --json
```

## Kapan Harus Menulis Adaptor Khusus di `crates/sin-core/src/ingest.rs`?
Jika berkas OPD memiliki tata letak sangat khusus (mis. *multi-row merged header* pada Excel BPKAD, tabel PDF multi-halaman kompleks, atau pagination CKAN/WebAPI BPS) sehingga parser generik menolak banyak baris (`observations_rejected > 0`):
1. Tambahkan parser deterministik khusus di `crates/sin-core/src/ingest.rs` (pakai pustaka murni Rust: `calamine`, `csv`, `lopdf`, `reqwest`, `serde_json`).
2. Tambahkan unit test offline (`cargo test -p sin-core`) menggunakan sampel non-PII.
3. Jalankan `cargo test --workspace` dan `bun run check:all` sebelum commit.

## Referensi Tambahan (*Load on Demand*)
- Panduan format spesifik (CSV/TSV, Excel `.xlsx/.xls/.ods`, PDF, REST/CKAN/SP2KP API, GeoJSON/SDMX) & contoh per tingkatan desa–nasional: baca [`references/format-playbook.md`](references/format-playbook.md).
- Tabel pemetaan fase GSBPM → kode indikator EPSS & label bukti jujur: baca [`references/gsbpm-epss-mapping.md`](references/gsbpm-epss-mapping.md).
