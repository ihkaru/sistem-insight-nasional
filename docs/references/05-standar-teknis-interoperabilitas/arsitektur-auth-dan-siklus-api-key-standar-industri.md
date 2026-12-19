# Arsitektur Autentikasi, Portal Pengembang API Key, & Konsol Admin (Standar Industri)

Terakhir diperbarui: `2026-12-19`

Dokumen ini merangkum prinsip standar industri hasil riset teknis untuk mekanisme autentikasi *end-to-end* pada `sin-server` (`laravel/rust-framework` + PostgreSQL 16), mencakup pendaftaran akun pengembang, penerbitan & siklus hidup API key, tata kelola administrator, pemulihan insiden, dan jejak audit keamanan.

---

## 1. Acuan Standar Industri

1. **OWASP API Security Top 10 (2023):**
   - *API1:2023 Broken Object Level Authorization (BOLA):* setiap operasi manajemen kunci dan tiket milik pengguna selalu memverifikasi kepemilikan `user_id` di lapisan kueri basis data.
   - *API2:2023 Broken Authentication:* sandi di-hash dengan **Argon2id**, token sesi berentropi 256-bit (CSPRNG), kunci disimpan sebagai hash SHA-256 (*show-once*), dan perbandingan rahasia memakai *constant-time comparison*.
   - *API4:2023 Unrestricted Resource Consumption:* *rate limiting* berjenjang per IP/rute autentikasi dan per `key_id` (`rate_limit_per_min`), disertai header standar `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`, dan `Retry-After`.
   - *API5:2023 Broken Function Level Authorization (BFLA):* pemisahan tegas antara peran `developer`, `operator`, dan `super_admin`, serta cakupan granular (*least privilege*) pada API key.
2. **NIST SP 800-63B (Digital Identity Guidelines):**
   - Panjang sandi minimum `10` karakter (maksimum `128`), mendukung spasi dan karakter Unicode tanpa aturan simbol artifisial yang memicu pola mudah ditebak.
   - Menolak daftar sandi umum/lemah dan sandi yang mengandung bagian alamat email.
   - *Timeout* sesi ganda: batas tidak aktif (*idle timeout* `24 jam` pengembang / `4 jam` admin) dan batas absolut (*absolute timeout* `7 hari` pengembang / `12 jam` admin).
3. **RFC 9457 (Problem Details for HTTP APIs):**
   - Seluruh kegagalan autentikasi/otorisasi mengembalikan `application/problem+json` dengan `type`, `title`, `status`, `detail`, `instance`, serta `error_code` mesin-terbaca tanpa membocorkan informasi sensitif atau keberadaan akun (*anti-enumeration*).
4. **Pola Format Kunci & Siklus Hidup Modern (Stripe / GitHub / OpenAI):**
   - Prefiks lingkungan eksplisit (`sin_live_`), segmen *lookup ID* non-rahasia untuk pencarian indeks `O(log n)`, entropi tinggi CSPRNG, dan **checksum CRC32** di ujung token untuk menolak kunci rusak/salah ketik dalam `O(1)` sebelum menyentuh PostgreSQL.
   - **Zero-Downtime Key Rotation:** jendela tumpang tindih (*grace period*) `0–168` jam sehingga sistem klien dapat beralih tanpa *downtime* sambil menerima header peringatan `X-SIN-Key-Warning`.

---

## 2. Arsitektur End-to-End

```mermaid
flowchart LR
    U["Pengembang / OPD / Peneliti"] --> P["Portal Akun (/akun)"]
    A["Administrator Hub"] --> AC["Konsol Admin (/admin/akses)"]
    P --> S["Sesi Server-Side (Cookie HttpOnly + CSRF)"]
    AC --> S
    S --> DB["PostgreSQL 16 (auth_users, auth_sessions, auth_recovery_tokens, api_keys, auth_incidents, auth_audit_logs)"]
    C["Klien API / Skrip / BI"] -->|"X-API-Key atau Bearer"| GW["Middleware require_api_key"]
    GW -->|"CRC32 -> Prefix -> SHA-256 -> IP Allowlist -> Quota -> Scope"| API["Endpoint Data /api/v1/*"]
    GW -->|"Telemetri & Audit"| DB
```

### Format API Key v2 (Kompatibel Mundur v1)
| Versi | Format Token | Validasi Cepat | Penyimpanan DB |
|---|---|---|---|
| **v2 (Default baru)** | `sin_live_<8hex_lookup>_<48hex_csprng>_<8hex_crc32>` | Cek prefiks + panjang + checksum CRC32 sebelum kueri DB | `key_prefix` (`sin_live_<8hex>`), `key_checksum`, `key_hash` (SHA-256) |
| **v1 (Legacy kompatibel)** | `sin_live_<64hex>` | Cek prefiks + panjang `73` karakter | `key_prefix` (17 karakter), `key_hash` (SHA-256) |

> **Aturan Privasi & Keamanan (`EA-02`):** Dilarang menyimpan kata sandi mentah, token sesi mentah, token pemulihan mentah, atau API key mentah di basis data maupun berkas log. Alamat IP pada `auth_audit_logs` disamarkan (*masked*) sebelum disimpan.

---

## 3. Matriks Peran & Cakupan (*Least Privilege*)

| Peran / Cakupan | Hak Akses Utama |
|---|---|
| `developer` | Masuk `/akun`, mengelola kunci sendiri (maksimal sesuai kuota `max_api_keys`), rotasi *grace period*, pencabutan mandiri, *panic revoke*, melihat sesi aktif, diagnosis kunci, & mengajukan tiket insiden/banding. |
| `operator` | Seluruh hak `developer` ditambah akses baca tinjauan pengguna, kunci, insiden, dan audit log untuk dukungan operasional. |
| `super_admin` | Kendali penuh `/admin/akses`: suspend/aktifkan akun, buka lockout, terbitkan kode pemulihan sandi satu kali, ubah kuota/IP allowlist kunci, cabut kunci darurat, selesaikan tiket insiden, dan telusuri audit log imutabel. |
| `read:all` | Seluruh endpoint pembacaan data (`GET /api/v1/*` non-admin). |
| `read:observations` | `/observations`, `/indicators`, `/trace`, `/contexts`, `/codelists`, `/activities`, `/actors`, `/runs`, `/artifacts`. |
| `read:dashboards` | `/growth-quality`, `/welfare`, `/macro-targets`, `/policy-brief`, `/governance`, `/quality`, `/diversity`, `/db/*`, `/doctor`, `/anomalies`, `/sources/*`. |
| `read:progress` | `/todos`, `/calendar`, `/timeline`, `/jurisdictions`, `/taxonomy`, `/architecture`. |
| `read:geo` | `/geo`, `/geo/mempawah/*`. |
| `read:documents` | `/documents`, `/search`, `/graph`. |
| `read:articles` | `/articles`, `/articles/{slug}`. |
| `write:admin` | Khusus kunci administrator (`SIN_API_KEY`) untuk operasi tulis, ingesti, dan administrasi. |

---

## 4. Penanganan Masalah & Respons Insiden

| Skenario Masalah | Mekanisme Standar yang Tersedia |
|---|---|
| **Kunci salah ketik / terpotong / bukan `sin_live_...`** | Endpoint & UI **Diagnostik Kunci** (`POST /api/v1/auth/diagnose`) memvalidasi struktur dan checksum CRC32 tanpa mengekspos kunci ke log. |
| **Kunci bocor di repositori publik / perangkat hilang** | Pengguna dapat mencabut satu kunci seketika atau menekan **Tombol Panik** (`POST /api/v1/auth/account/panic-revoke`) untuk mencabut semua kunci dan sesi aktif sekaligus. |
| **Rotasi tanpa *downtime* pada server produksi** | `POST /api/v1/auth/account/keys/{key_id}/rotate` mendukung `grace_hours` (`0–168` jam); kunci lama berstatus `rotating` hingga `grace_until` dan mengirim header `X-SIN-Key-Warning`. |
| **Lupa sandi (dengan atau tanpa server SMTP)** | Pengguna mengajukan reset (`POST /api/v1/auth/password-reset/request`) yang otomatis membuat tiket `password_recovery`; admin dapat menerbitkan **Kode Pemulihan Satu Kali** (TTL `30` menit, SHA-256) yang juga mencabut seluruh sesi lama & membuka lockout. |
| **Salah sandi berulang (*brute-force*)** | Lockout otomatis selama `15` menit setelah `5` kali gagal berturut-turut; admin dapat membuka kunci via `unlock`. |
| **Penyalahgunaan kuota / kunci mencurigakan** | Admin dapat menurunkan `rate_limit_per_min`, membatasi `allowed_ips` (exact IP / CIDR IPv4), mencabut kunci tertentu, atau menangguhkan akun (*cascade*: seluruh sesi & kunci akun otomatis ditolak). |
| **Pengajuan banding / kenaikan kuota / keluhan** | Tiket `auth_incidents` (`key_leak`, `quota_increase`, `suspension_appeal`, `password_recovery`, `technical_issue`) dengan status `open`, `in_review`, `resolved`, atau `rejected` beserta catatan resolusi admin. |

---

## 5. Variabel Lingkungan Produksi (Coolify / `.env`)

- `SIN_AUTH_REGISTRATION_MODE`: `open` (default, langsung aktif) atau `approval_required` (menunggu persetujuan admin).
- `SIN_ADMIN_EMAIL` & `SIN_ADMIN_PASSWORD`: bootstrap idempoten akun `super_admin` pertama saat server terhubung ke PostgreSQL (hanya disimpan di secret manager Coolify, tidak pernah di-commit).
- `SIN_COOKIE_SECURE`: `true` pada HTTPS produksi (otomatis aktif bila `APP_ENV=production` atau `APP_URL` diawali `https://`).
- `SIN_RATE_LIMIT_AUTH_PER_MIN`: batas permintaan login/register/reset per IP (default `20/menit`).
