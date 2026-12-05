# ADR-0004: Database Sentral PostgreSQL 16 (SDMX+ JSONB + GIN), Konteks GSBPM, Provenance Penuh, & Worker/Scheduler Rust

- **Tanggal:** `2026-12-05` *(direvisi: konsolidasi PostgreSQL-only oleh arsitek)*
- **Status:** Diterima
- **Terkait:** [`ADR-0002`](ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md), [`ADR-0003`](ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md), `EA-01`, `EA-02`, `EA-04`, `EA-09`

## Konteks
Pengambilan keputusan berbasis bukti lintas tingkatan (**Desa → Kecamatan → OPD → Kabupaten/Kota → Provinsi → Nasional**) agar program pemerintah benar-benar terasa di kesejahteraan mikro warga membutuhkan penyimpanan sentral yang:
1. **Lebih fleksibel dari SDMX tradisional** — mampu menampung observasi multi-dimensi dari sumber heterogen (PDF, Excel `.xlsx`/`.xls`/`.ods`, CSV, JSON/REST API, SDMX, GeoJSON) tanpa migrasi kolom tiap kali OPD memiliki rincian baru, sekaligus cepat disaring pada dimensi apa pun.
2. **Menyimpan konteks proses bisnis GSBPM & log validasi kualitas** agar efektivitas validasi data (akurasi `20201`, ketepatan waktu `20302`, keterbandingan `20501`, konsistensi `20502`, kualitas Walidata `40103`) terpantau otomatis.
3. **Menjamin *end-to-end provenance* (W3C PROV-O)** — setiap angka yang tampil pada deck, CLI, atau API dapat ditelusuri mundur sampai berkas mentah (`SHA-256`), proses ingest (`git_commit_sha` + skrip + hasil validasi), dan **instansi/pengumpul datanya (`entity_id`)**.
4. **Mendukung worker & scheduler** murni Rust yang siap dideploy di Docker/Coolify (ThinkStation) tanpa perbedaan perilaku (*dev/prod parity drift*) antara mesin pengembang dan server produksi.

## Keputusan
1. **Database Sentral Tunggal: PostgreSQL 16 (`JSONB` Native + GIN Index + Arsip Mentah Ber-SHA256):**
   - **Bronze (Arsip Mentah Tak Berubah):** berkas/payload asli disimpan berdasar hash `SHA-256` dengan label privasi (`TERBUKA`/`TERBATAS`/`TERTUTUP`) dan metadata pengumpul data (`metadata JSONB`).
   - **Silver & Gold + Konteks GSBPM + Provenance (`sqlx::PgPool`):** 11 tabel relasional PostgreSQL native dengan kolom `dimensions JSONB`, `attributes JSONB`, `detail JSONB`, `passed BOOLEAN`, dan **GIN Index (`USING gin (dimensions jsonb_path_ops)`)** untuk filter dimensi dinamis (`dimensions @> $filter::jsonb` lewat `sin query --dim key=value` maupun `GET /api/v1/observations?dim_json=...`).
   - **Satu Engine Konsisten (PostgreSQL-Only):** baik pengembangan lokal (kontainer `postgres:16-alpine` via Docker/Podman) maupun produksi di **Coolify (ThinkStation)** memakai PostgreSQL 16 yang sama persis. Operasi CLI ringan (`sin todo`, `sin schema`, dan `sin ingest --dry-run`) tetap berjalan 100% offline tanpa memerlukan koneksi database.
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
