# ADR-0005: Pola Ingesti Sumber Heterogen, Hibrida Deterministik + Coding Agent (`ai.dvlpid.my.id`), & Pemisahan Yurisdiksi Satker vs Wilayah

- **Tanggal:** `2026-12-05`
- **Status:** Diterima
- **Terkait:** [`ADR-0004`](ADR-0004-database-sentral-sdmx-gsbpm-provenance-dan-worker.md), `EA-01`, `EA-02`, `EA-04`, `EA-09`, `RISK-02`, `RISK-06`

## Konteks

Dalam praktik nyata lintas tingkatan (**Desa → Kecamatan → OPD → Kab/Kota → Provinsi → Nasional**), sumber data tidak pernah seragam:
1. **Kemampuan deteksi perubahan berbeda-beda:** sebagian sumber punya `last_update` / daftar periode (`BPS WebAPI`), sebagian hanya punya HTTP `ETag`/`Last-Modified` (`DJPK`), sebagian lagi tidak punya penanda waktu yang andal atau tanggal ubahnya berupa *bulk upload* seragam (`CKAN Bank Oneda`, file Excel/PDF OPD).
2. **Ritme terbit berbeda-beda:** ada yang harian/mingguan (`SP2KP`), bulanan (`Inflasi BPS`), tahunan (`Susenas`, `Sakernas`, `APBD`), hingga ad-hoc non-periodik (`Perda`, `RPJMD`, transkrip rapat, sensus 10 tahunan `SE2026`).
3. **Variasi skema bahkan di dalam satu institusi:** pada `BPS WebAPI`, variabel antar-satker atau lintas-tahun berbeda struktur (`turtahun` metadata `95` sementara kunci `datacontent` memakai `0` atau `85`; `turvar` tahun lama memakai `0` tanpa disagregasi gender).
4. **Satu Satker bisa menaungi lebih dari satu wilayah (kasus pemekaran / DOB):** secara administratif dan kelembagaan di Indonesia, satu BPS Kabupaten/Kota induk kerap menaungi wilayah pemekaran (Daerah Otonom Baru) sebelum satker BPS baru terbentuk (contoh historis: Kab. Pontianak/Mempawah `6104` dan Kab. Kubu Raya `6112`), serta satu domain WebAPI (`6104` atau `6100`) merilis tabel pembanding berisi banyak kode `ref_area` kabupaten/kota sekaligus.

## Keputusan

Mengadopsi tiga pola arsitektur terpadu *(disintesis dari praktik industri Medallion/Content-Hash, Hybrid Deterministic + Self-Healing Agentic Pipeline, dan SDMX 3.0 Geospatial — dicatat sebagai `sumber-web-sekunder`)*:

### 1. Tangga Deteksi Perubahan 4-Tier (*4-Tier Change Detection Ladder*) + Medallion Idempoten

Setiap sumber terdaftar pada `source_watermarks` dengan strategi deteksi perubahan dan ritme (*cadence*) yang eksplisit — bukan satu mekanisme dipaksakan ke semua sumber:

| Tier | Mekanisme Deteksi | Kapan Dipakai | Contoh di Sistem Ini |
|---|---|---|---|
| **Tier 1: Cursor / Upstream Timestamp** | `upstream_last_modified` + daftar periode tersedia | Sumber punya metadata waktu rilis & daftar periode andal | `BPS WebAPI` (`list/model/th` + `last_update`) |
| **Tier 2: HTTP Conditional (`ETag`/`HEAD`)** | `If-None-Match` / `ETag` / `Last-Modified` | Sumber file/API HTTP statis tanpa cursor JSON | `DJPK SIKD`, resource URL `CKAN` |
| **Tier 3: Content-Hash Diff (Bronze SHA-256 + Bitemporal `series_key`)** | Unduh mentah → hitung `SHA-256` payload; jika identik dengan Bronze, *no-op*. Jika berubah, parse & upsert bitemporal sehingga hanya baris yang nilainya berubah yang membentuk revisi | Sumber **tanpa** `last_update` andal atau terkena *bulk re-upload* (mis. CKAN seragam 4–5 Des) | Excel/CSV OPD, portal statis, `DSSD` |
| **Tier 4: Event / Manual Trigger** | Dipicu file-drop, CLI (`sin ingest`), atau webhook; **tidak** di-poll berkala | Sumber non-periodik / ad-hoc | `Perda`, `RPJMD`, `SK`, transkrip YouTube (`yt.dvlpid.my.id`), rilis khusus |

### 2. Pola Hibrida: *Deterministic Fast Path + Quarantine + Agentic Synthesis & Repair* (`https://ai.dvlpid.my.id`)

> **Aturan Keras:** Jangan pernah menjalankan LLM/Coding Agent pada setiap baris data di jalur produksi rutin.

1. **Jalur Cepat Deterministik (*99% eksekusi rutin*):** binary Rust (`sin-core`, `sin-server`) dan slice TypeScript menjalankan parsing, validasi GSBPM, hashing SHA-256, dan upsert bitemporal dengan biaya token nol, latensi milidetik, dan reproduktibilitas 100%.
2. **Lapisan Karantina (*Trap & Quarantine*):** saat terjadi *schema drift* (kolom berganti nama seperti `relisasi`, variasi `turtahun`/`turvar` BPS antar-satker, header Excel bertingkat OPD, atau PDF tak terstruktur), mesin deterministik mengisolasi artefak mentah ke Bronze (`raw_artifacts`) + menandai `source_watermarks.check_status = 'error'` beserta *schema diff* — tanpa merusak tabel `observations` aktif.
3. **Lapisan Sintesis & Perbaikan Agen (*Coding Agent* via `https://ai.dvlpid.my.id`):**
   - Infrastruktur Coolify sudah menyediakan **`agy-acp-gateway`** (`https://ai.dvlpid.my.id`, port `18890`, protokol OpenAI `/v1/chat/completions` & ACP Pure-API dengan *idle hibernation* 0 MB RAM).
   - Agen hanya dipanggil saat: (a) sumber baru tak dikenal masuk, (b) artefak terkarantina karena *schema drift*, atau (c) ekstraksi tabel dokumen PDF/gambar tak terstruktur.
   - **Keluaran agen adalah kode/konfigurasi deterministik + uji unit** yang diverifikasi lewat `--dry-run` & `cargo test` / `bun test`, bukan menyuntik angka langsung tanpa bukti. Perubahan skema berdampak besar wajib *Human-in-the-Loop* (PR + tinjauan arsitek). Begitu digabung, eksekusi berikutnya kembali ke Jalur Cepat Deterministik berbiaya nol.
4. **Batas Privasi (`EA-02`):** `ai.dvlpid.my.id` hanya boleh menerima payload Zona 2 (data terbuka/agregat aman atau header skema teranonimisasi), **dilarang keras** menerima mikrodata Zona 1 (`SE2026`/`DTSEN` BNBA/PII). Kunci `AI_GATEWAY_API_KEY` hanya disuntik lewat environment/Infisical.

### 3. Pemisahan Tegas `DATA_PROVIDER` (Satker) vs `REF_AREA` (Wilayah) + `authority_jurisdictions` Bitemporal

Mengadopsi pemisahan dimensi inti SDMX 3.0 *(sumber-web-sekunder: dokumentasi SDMX & EFGS)*:

1. **Jangan pernah mengasumsikan relasi 1-ke-1 antara Satker BPS (`bps_domain` / `collector_entity_id`) dengan Wilayah Administratif (`ref_area_code`).**
   - Sebelum perbaikan ini, parser `sync_bps_with_options` menandai seluruh 15 baris tabel pembanding 14 kab/kota dari domain `6104` dengan `ref_area_code = '6104'`.
   - Setelah perbaikan (`resolve_bps_vervar_area`), setiap kode wilayah BPS 4-digit valid pada `vervar` (`6100`, `6101`..`6172`) langsung memetakan `ref_area_code` dan `ref_area_tier` ke **wilayah aktualnya**, sementara `collector_entity_id` (`kab-6102-bps` vs `prov-61-bps`) dan `dimensions.bps_domain` mencatat **satker penerbitnya**.
2. **Tabel Jembatan Many-to-Many Bitemporal `authority_jurisdictions` (Tabel #17 PostgreSQL):**
   - Menyimpan relasi `(satker_entity_id, bps_domain_code, ref_area_code, jurisdiction_role, valid_from, valid_to, legal_basis, verification)`.
   - Menangani penuh kasus **1 Satker menaungi N Wilayah** (satker induk mengampu DOB hasil pemekaran sebelum satker DOB berdiri) maupun **1 Wilayah dilayani N Satker** (satker kab/kota primer + satker provinsi pembanding + perubahan historis lintas waktu).
   - Untuk perbandingan runtun waktu lintas pemekaran (split wilayah $A \rightarrow A_1 + A_2$), kode wilayah lama tidak ditimpa (`geo_units.valid_from/valid_to/replaced_by`), dan setiap penggabungan/disagregasi lintas batas harus menyimpan bobot/metadata secara eksplisit tanpa mencampur angka secara diam-diam.

## Alternatif yang Ditolak
- **Menjalankan LLM pada setiap siklus ingest rutin:** ditolak karena mahal, lambat, non-deterministik, dan rentan halusinasi numerik.
- **Memaksakan satu strategi `last_update` untuk semua sumber:** ditolak karena gagal pada berkas OPD yang diunggah ulang secara massal atau tidak memiliki timestamp perubahan isi.
- **Menyimpan 1 kolom `satker_id` tunggal pada `geo_units`:** ditolak karena tidak mampu memodelkan transisi historis pemekaran wilayah dan peran ganda (primer vs pengampu DOB vs provinsi).

## Konsekuensi & Tindak Lanjut
- `crates/sin-core/src/sync.rs` diperbarui dengan `resolve_bps_vervar_area`, fallback legacy `turtahun`/`turvar`, pelestarian `bps_available_years`, serta pengecekan domain `6104` & `6100`.
- `crates/sin-core/src/store.rs` & `db_health.rs` menambahkan tabel #17 `authority_jurisdictions`, memperbaiki regex periode `^(?:19|20)[0-9]{2}`, dan melacak kelengkapan domain BPS `6100` (314 variabel) secara terpisah dari `6104` (435).
- `docker-compose.coolify.yml` & `.env.example` menambahkan konfigurasi opsional `AI_GATEWAY_URL=https://ai.dvlpid.my.id`.
