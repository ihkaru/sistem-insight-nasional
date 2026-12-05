# Referensi Lengkap CLI `sin` & Backend `sin-server`

## 1. Konfigurasi Koneksi (`sin config`) & Variabel Lingkungan

Prioritas pembacaan konfigurasi CLI `sin`: **Flag CLI (`--base-url`, `--api-key`, `--database-url`) > Variabel Lingkungan > Berkas `~/.config/sin/config.json` (izin `0600`, selalu di luar repo Git)**.

| Variabel / Flag | Fungsi | Contoh |
|---|---|---|
| `SIN_BASE_URL` / `--base-url` | URL server `sin-server` (mengaktifkan mode Remote API tanpa perlu membuka port PostgreSQL) | `https://sin-api.example.go.id` |
| `SIN_API_KEY` / `--api-key` | Token autentikasi `Authorization: Bearer <key>` (atau `X-API-Key`) | *(dari secret manager / Infisical)* |
| `SIN_API_KEYS` *(server)* | Daftar beberapa API key dipisah koma pada `sin-server` (rotasi key / pisah token BPS vs Diskominfo) | *(env Coolify)* |
| `SIN_CONFIG_PATH` / `--config` | Lokasi berkas konfigurasi CLI kustom | `~/.config/sin/config.json` |
| `--local` | Abaikan `base_url` sementara dan jalankan lokal / direct PostgreSQL | `sin --local todo --ready` |
| `DATABASE_URL` atau `SIN_DATABASE_URL` | Koneksi PostgreSQL 16 (`JSONB` + GIN) untuk mode koneksi langsung dan `sin-server` | `postgres://sin_app:sin_dev@127.0.0.1:5432/sin_central` |
| `SIN_REPO_ROOT` | Akar repositori (otomatis dideteksi ke atas mencari `docs/roadmap/roadmap.json`) | `.` |
| `SIN_BRONZE_DIR` | Direktori penyimpanan arsip mentah *Bronze* ber-SHA256 | `/data/bronze` |
| `QUEUE_CONNECTION` | Driver antrean worker `laravel-rust` (`database` memakai tabel `jobs` PostgreSQL) | `database` |

### Perintah Manajemen Konfigurasi (`sin config`)
```bash
echo "$KEY" | sin config set --base-url https://sin-api.example.go.id --api-key-stdin --json
sin config show --json
sin config ping --json
sin config unset --clear-api-key --json
sin config unset --all --json
```

## 2. Semantic Exit Codes (`sin`)

| Kode | Nama | Arti & Tindakan Agen |
|---:|---|---|
| `0` | `OK` | Eksekusi berhasil; baca `next_actions` untuk langkah lanjutan. |
| `2` | `VALIDATION_ERROR` | Argumen, format berkas, `--dim-json`, atau URL PostgreSQL tidak valid — perbaiki input sebelum mengulang. |
| `3` | `POLICY_BLOCKED` | **STOP:** Guardrail privasi (`EA-02`) atau rahasia (`RISK-09`) mendeteksi kolom PII/BNBA (`nik`, `no_kk`, `nama_kk`, `*_by_user`, dll.) atau token mentah. Jangan paksa masuk Zona 2; bersihkan atau proses di Enklave Zona 1. |
| `4` | `NOT_FOUND` | Berkas sumber, `obs_id`, atau `roadmap.json` tidak ditemukan. |
| `5` | `EXTERNAL_OR_IO` | Koneksi PostgreSQL gagal, HTTP eksternal gagal, atau I/O error. |

## 3. Endpoint REST API `sin-server` (`laravel-rust`)

Dijalankan dari satu binary `sin-server` (port default `8000`, siap di belakang proxy Coolify):

| Metode & Path | Fungsi | Parameter Utama |
|---|---|---|
| `GET /up` | Healthcheck kontainer Docker/Coolify | — |
| `GET /api/v1/health` | Status layanan, versi `laravel-rust`, engine `postgresql-jsonb-gin`, zona privasi | — |
| `GET /api/v1/todos` | Daftar to-do terpilah dari `roadmap.json` | `executor`, `ready`, `wave`, `priority_tier`, `include_done`, `include_deferred` |
| `GET /api/v1/observations` | Kueri observasi SDMX+ bitemporal + konteks pakar + validasi | `indicator`, `area`, `tier`, `period`, `collector`, `dim_json` (JSONB `@>`), `as_of` (RFC3339), `include_history`, `limit` |
| `GET /api/v1/trace/{obs_id}` | Silsilah W3C PROV-O utuh dari `obs_id` sampai pengumpul data & SHA-256 | path `obs_id` |
| `GET /api/v1/quality` | Rapor kualitas validasi GSBPM & ringkasan per indikator EPSS | `collector`, `epss` |
| `GET /api/v1/diversity` | Audit cepat keragaman data (RPJMD, 23 OPD, DSSD, 67 Desa, sumber multimodal, & metrik PostgreSQL live) | `focus` (`all\|rpjmd\|opd\|dssd\|desa\|sources\|db`), `with_db` |
| `GET /api/v1/search` | Full-Text Search (`tsvector` GIN) lintas PDF/dokumen dan konteks pakar | `q`, `tier`, `limit` |
| `GET /api/v1/graph` & `POST /api/v1/graph/links` | Telusuri & simpan tautan graf lintas entitas (APBD ↔ RPJMD ↔ OPD ↔ Desa ↔ EPSS) | `node` (`type:id`), `relation`, `limit` |
| `GET /api/v1/geo` | Daftar hierarki wilayah temporal (`geo_units`: 1 prov, 1 kab, 9 kec, 67 desa) | `parent`, `tier`, `limit` |
| `POST /api/v1/ingest/dispatch` | Jalankan ingest langsung (`async_mode: false`) atau dorong ke antrean `laravel::queue` (`async_mode: true`, HTTP `202`) | JSON `{ kind: "snapshot"\|"file"\|"api", source, collector_entity_id, tier, dry_run, async_mode }` |
| `GET / POST /api/v1/deck/reactions` | Baca & simpan kartu reaksi audiens Slide 14 prototipe deck | JSON `{ role, forum, makes_sense, useful, requested_addition }` |

## 4. Perintah Console, Worker, & Scheduler (`sin-server`)

```bash
sin-server migrate --force                                       # Buat tabel queue PostgreSQL (`jobs`, `failed_jobs`, `job_batches`)
sin-server                                                       # Jalankan HTTP REST API
sin-server queue:work --queue=ingest,default --sleep=3 --tries=3 # Jalankan background worker ingest
sin-server schedule:work                                         # Jalankan scheduler sinkronisasi berkala
sin-server schedule:list                                         # Lihat daftar jadwal cron aktif
sin-server sin:todo                                              # Ringkasan backlog siap jalan dari container
sin-server sin:ingest-snapshot                                   # Muat snapshot Mempawah ke PostgreSQL
sin-server sin:quality                                           # Cetak rapor validasi GSBPM/EPSS
```
