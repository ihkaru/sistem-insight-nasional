# ADR-0004: Database Sentral Unified Multi-Model PostgreSQL 16 v2 (SDMX+ Bitemporal, Geo Temporal, Full-Text, Knowledge Graph, & Worker/Scheduler Rust)

- **Tanggal:** `2026-12-05` *(revisi v2: peningkatan ke Unified Multi-Model PostgreSQL 16)*
- **Status:** Diterima
- **Terkait:** [`ADR-0002`](ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md), [`ADR-0003`](ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md), `EA-01`, `EA-02`, `EA-04`, `EA-06`, `EA-09`

## Konteks
Pengambilan keputusan berbasis bukti lintas tingkatan (**Desa → Kecamatan → OPD → Kabupaten/Kota → Provinsi → Nasional**) agar program pemerintah benar-benar terasa di kesejahteraan mikro warga membutuhkan penyimpanan sentral yang:
1. **Lebih fleksibel dari SDMX tradisional** — mampu menampung observasi multi-dimensi dari sumber heterogen (PDF, Excel `.xlsx`/`.xls`/`.ods`, CSV, JSON/REST API, SDMX, GeoJSON) tanpa migrasi kolom tiap kali OPD memiliki rincian baru, sekaligus cepat disaring pada dimensi apa pun.
2. **Menyimpan konteks proses bisnis GSBPM & log validasi kualitas** agar efektivitas validasi data (akurasi `20201`, ketepatan waktu `20302`, keterbandingan `20501`, konsistensi `20502`, kualitas Walidata `40103`) terpantau otomatis.
3. **Menjamin *end-to-end provenance* (W3C PROV-O)** — setiap angka yang tampil pada deck, CLI, atau API dapat ditelusuri mundur sampai berkas mentah (`SHA-256`), proses ingest (`git_commit_sha` + skrip + hasil validasi), dan **instansi/pengumpul datanya (`entity_id`)**.
4. **Mendukung worker & scheduler** murni Rust yang siap dideploy di Docker/Coolify (ThinkStation) tanpa perbedaan perilaku (*dev/prod parity drift*) antara mesin pengembang dan server produksi.

## Keputusan
1. **Database Sentral Tunggal: *Unified Multi-Model* PostgreSQL 16 v2 (15 Tabel Terikat `FOREIGN KEY`, Nol Database Tambahan):**
   - **Bronze Idempoten (Arsip Mentah Tak Berubah):** berkas/payload asli disimpan berdasar kunci unik `(activity_id, sha256)` dengan label privasi (`TERBUKA`/`TERBATAS`), `metadata JSONB`, dan referensi `actors(entity_id)`.
   - **SDMX+ *Shredded* + *Bitemporal* + Ketidakpastian Survei (`observations`):**
     - Kolom inti terindeks B-Tree (`indicator_id`, `ref_area_code`, `ref_area_tier`, `time_period`, `obs_value`) + kolom ketidakpastian kelas satu (`obs_status`: `provisional|final|audited|revised`, `rse_pct`, `ci_lower`, `ci_upper`, `sample_n`, `reliability_grade`) + kolom dimensi/atribut dinamis `JSONB` berindeks GIN (`jsonb_path_ops`).
     - **Idempotent & Bitemporal Versioning:** setiap series memiliki `series_key` (SHA-256 kanonis). Ingest ulang nilai identik tidak menggandakan baris; revisi nilai (*Unaudited → Audited*) menutup baris lama (`is_current = FALSE`, `valid_to = NOW()`, `superseded_by`) dan menambah `revision_no + 1` sehingga kueri *time-travel* (`--as-of`) bekerja akurat.
   - **Hierarki Wilayah Temporal (`geo_units`, siap *opt-in* PostGIS):** menyimpan crosswalk 10-digit Kemendagri ↔ BPS, `parent_geo_id`, `valid_from/valid_to`, `replaced_by`, dan `aliases JSONB` (mis. *Siantan ↔ Jongkat*), diisi otomatis dari `Wilkerstat 2026_1` (`1` kab, `9` kec, `67` desa).
   - **Gudang Dokumen & Pencarian Full-Text (`knowledge_documents`, `document_chunks`, siap *opt-in* `pgvector`):** PDF Perda/SK/notulensi/dosier dipecah ke `document_chunks` dengan kolom `content_tsv TSVECTOR GENERATED ALWAYS ... STORED` + indeks GIN untuk pencarian teks cepat (`sin search`).
   - **Graf Relasi Lintas Entitas (`entity_links`):** tabel *property graph* ringan (terinspirasi DDI-CDI) yang menghubungkan `subkegiatan APBD` ↔ `program OPD` ↔ `indikator RPJMD` ↔ `wilayah desa` ↔ `indikator EPSS`.
   - **Konteks Proses Bisnis GSBPM, Validasi EPSS, & Umpan Balik (`ingestion_runs`, `validation_checks`, `expert_contexts`, `insight_citations`, `deck_reactions`).**
   - **Satu Engine Konsisten (PostgreSQL-Only):** pengembangan lokal (kontainer `postgres:16-alpine` via Docker/Podman) maupun produksi di **Coolify (ThinkStation)** memakai PostgreSQL 16 yang sama; CLI ringan (`todo`, `schema`, `ingest --dry-run`) tetap 100% offline. Ekstensi `PostGIS` dan `pgvector` bersifat *opt-in* di masa depan tanpa mengubah skema inti.
2. **Pustaka Ingesti & Worker Murni Rust yang Matang:**
   - Tabular Excel/ODS: **`calamine`**; CSV/TSV: **`csv`**; PDF: **`lopdf`**; API HTTP/REST/CKAN/WebAPI/SP2KP: **`reqwest`** (`rustls-tls`); Hashing bukti mentah: **`sha2`**; Database: **`sqlx`** (`postgres`, `json`, `chrono`).
   - **Worker & Scheduler:** menggunakan fitur bawaan **`laravel-rust` (`0.2`, `github.com/laravel/rust-framework`, feature `database-postgres`)** yaitu `laravel::queue` (`#[job]`, retries, chains, batches pada tabel `jobs`/`failed_jobs` PostgreSQL) dan `laravel::schedule` (`#[schedule::tasks]`) dalam satu binary `sin-server` yang sama.
3. **Pola *Code-as-Ingestor* (Manusia + Coding Agent + Agent Skills Open Standard):**
   - Coding Agent (dengan skill berstandar terbuka [`agentskills.io`](https://agentskills.io) di `.agents/skills/sin-cli/` dan `.agents/skills/data-ingestor/`) menulis, menguji `--dry-run`, dan menjalankan adaptor sumber baru lintas 6 tingkatan pemerintahan.
4. **Deployment Docker / Coolify (ThinkStation):**
   - Multi-stage `Dockerfile` + `docker-compose.coolify.yml` menjalankan 4 layanan: **PostgreSQL 16**, **API HTTP** (`sin-server`, healthcheck `/up`), **Queue Worker** (`sin-server queue:work --queue=ingest,default`), dan **Scheduler** (`sin-server schedule:work`) berbagi volume arsip Bronze.

## Batas Privasi & Alternatif yang Ditolak
- **Batas privasi (`EA-02`):** Database sentral PostgreSQL berada di Zona 2 (hanya data terbuka & agregat aman bebas BNBA). Data mikro mentah `SE2026`/`DTSEN` tetap di Zona 1 Enklave Internal BPS.
- **Dual engine SQLite + PostgreSQL atau DuckDB/`bun:sqlite`:** ditolak setelah peninjauan arsitek agar sistem tidak menanggung kompromi skema (`TEXT` sebagai pengganti `JSONB`, `INTEGER` sebagai pengganti `BOOLEAN`, duplikasi driver `sqlx::AnyPool`), serta langsung menikmati indeks GIN `JSONB` dan konsistensi penuh dengan Coolify.
- **OECD `.Stat Suite` utuh:** ditolak karena stack .NET/SQL Server/Solr terlalu berat dan mahal untuk efisiensi daerah; model konseptual SDMX/GSBPM-nya tetap diadopsi.
- **ETL GUI tertutup:** ditolak karena kurang fleksibel terhadap variasi berkas OPD dan tidak memanfaatkan kekuatan terbesar Coding Agent dalam menulis kode deterministik + uji otomatis.
