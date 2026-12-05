# ADR-0004: Database Sentral SDMX+, Konteks Proses Bisnis GSBPM, Provenance Penuh, dan Worker/Scheduler Rust

- **Tanggal:** `2026-12-05`
- **Status:** Diterima
- **Terkait:** [`ADR-0002`](ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md), [`ADR-0003`](ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md), `EA-01`, `EA-02`, `EA-04`, `EA-09`

## Konteks
Pengambilan keputusan berbasis bukti lintas tingkatan (**Desa → Kecamatan → OPD → Kabupaten/Kota → Provinsi → Nasional**) membutuhkan penyimpanan sentral yang:
1. **Lebih fleksibel dari SDMX tradisional** — mampu menampung observasi multi-dimensi dari sumber heterogen (PDF, Excel `.xlsx`/`.xls`/`.ods`, CSV, JSON/REST API, SDMX, GeoJSON) tanpa migrasi kolom tiap kali OPD memiliki rincian baru.
2. **Menyimpan konteks proses bisnis GSBPM & log validasi kualitas** agar efektivitas validasi data (akurasi `20201`, ketepatan waktu `20302`, keterbandingan `20501`, konsistensi `20502`, kualitas Walidata `40103`) terpantau otomatis.
3. **Menjamin *end-to-end provenance* (W3C PROV-O)** — setiap angka yang tampil pada deck, CLI, atau API dapat ditelusuri mundur sampai berkas mentah (`SHA-256`), proses ingest (`git_commit_sha` + skrip + hasil validasi), dan **instansi/pengumpul datanya (`entity_id`)**.
4. **Mendukung worker & scheduler** murni Rust yang siap dideploy di Docker/Coolify (ThinkStation) sekaligus jalan lokal tanpa server di laptop BPS/Diskominfo.

## Keputusan
1. **Persisten Hibrida Ringan (Skema Identik SQLite ↔ PostgreSQL + Arsip Mentah Ber-SHA256):**
   - **Bronze (Arsip Mentah Tak Berubah):** berkas/payload asli disimpan berdasar hash `SHA-256` dengan label privasi (`TERBUKA`/`TERBATAS`/`TERTUTUP`) dan metadata pengumpul data.
   - **Silver & Gold + Konteks GSBPM + Provenance (`sqlx`):** satu skema relasional + kolom dimensi/atribut dinamis JSON/JSONB terdiri atas 5 kelompok tabel: (1) `actors`, `statistical_activities`, `raw_artifacts`; (2) `indicators`, `codelists`; (3) `observations` (dimensi & atribut dinamis + wajib `ingestion_run_id`); (4) `ingestion_runs`, `validation_checks` (fase GSBPM & kode EPSS), `expert_contexts`; (5) `gold_aggregates`, `insight_citations`, `deck_reactions`.
   - Jalan lokal memakai **SQLite** (0 server) untuk CLI & Coding Agent, dan memakai **PostgreSQL** saat dideploy di Coolify tanpa mengubah kode domain di `crates/sin-core`.
2. **Pustaka Ingesti & Worker Murni Rust yang Matang:**
   - Tabular Excel/ODS: **`calamine`**; CSV/TSV: **`csv`**; PDF: **`lopdf`**; API HTTP/REST/CKAN/WebAPI/SP2KP: **`reqwest`** (`rustls-tls`); Hashing bukti mentah: **`sha2`**; Database: **`sqlx`** (`sqlite` + `postgres`).
   - **Worker & Scheduler:** menggunakan fitur bawaan **`laravel-rust` (`0.2`, `github.com/laravel/rust-framework`)** yaitu `laravel::queue` (`#[job]`, retries, chains, batches, driver database/Redis) dan `laravel::schedule` (`#[schedule::tasks]`, anti-overlap) dalam satu binary `sin-server` yang sama.
3. **Pola *Code-as-Ingestor* (Manusia + Coding Agent + Custom Skill):**
   - Coding Agent (dengan skill `.agents/skills/data-ingestor/SKILL.md` dan `.agents/skills/sin-cli/SKILL.md`) menulis dan menguji adaptor/normalizer sumber baru, lalu mengeksekusi lewat `sin ingest` atau mendaftarkannya sebagai job `sin-server`.
4. **Deployment Docker / Coolify (ThinkStation):**
   - Multi-stage `Dockerfile` + `docker-compose.coolify.yml` menjalankan 3 peran dari satu binary rilis `sin-server`: **API HTTP** (`/up` healthcheck), **Queue Worker** (`queue:work`), dan **Scheduler** (`schedule:work`) berbagi PostgreSQL dan volume arsip Bronze.

## Batas Privasi & Alternatif yang Ditolak
- **Batas privasi (`EA-02`):** Database sentral berada di Zona 2 (hanya data terbuka & agregat aman bebas BNBA). Data mikro mentah `SE2026`/`DTSEN` tetap di Zona 1 Enklave Internal BPS.
- **OECD `.Stat Suite` utuh:** ditolak karena stack .NET/SQL Server/Solr terlalu berat dan mahal untuk efisiensi daerah; model konseptual SDMX/GSBPM-nya tetap diadopsi.
- **ETL GUI tertutup:** ditolak karena kurang fleksibel terhadap variasi berkas OPD dan tidak memanfaatkan kekuatan terbesar Coding Agent dalam menulis kode deterministik + uji otomatis.
