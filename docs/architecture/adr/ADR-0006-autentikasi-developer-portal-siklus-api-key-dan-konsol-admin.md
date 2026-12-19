# ADR-0006: Autentikasi Portal Pengembang, Siklus API Key v2, & Konsol Admin

- **Tanggal:** `2026-12-19`
- **Status:** Diterima
- **Terkait:** [`ADR-0003`](ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md), [`ADR-0004`](ADR-0004-database-sentral-sdmx-gsbpm-provenance-dan-worker.md), [`arsitektur-auth-dan-siklus-api-key-standar-industri.md`](../../references/05-standar-teknis-interoperabilitas/arsitektur-auth-dan-siklus-api-key-standar-industri.md)

## Konteks
Sebelumnya, `sin-server` hanya menyediakan registrasi mandiri API key tanpa akun (`POST /api/v1/auth/keys/register`) berbasis satu format v1 (`sin_live_<64hex>`) dan kunci admin tunggal via environment (`SIN_API_KEY`). Jika seorang pengguna kehilangan API key mentah, mengalami kebocoran di banyak perangkat, lupa siapa pemilik kunci, atau perlu ditangguhkan akibat penyalahgunaan kuota, belum ada lapisan identitas pengguna, sesi aman, rotasi *grace period*, penegakan cakupan granular/IP allowlist, tiket penanganan insiden, maupun jejak audit imutabel.

## Keputusan
1. **Lapisan Identitas & Sesi Server-Side (`auth_users`, `auth_sessions`, `auth_recovery_tokens`):**
   - Hash sandi menggunakan **Argon2id** (`argon2` crate, `m=19456 KiB, t=2, p=1`) mengikuti kebijakan panjang NIST SP 800-63B (`10–128` karakter).
   - Sesi disimpan *stateful* di PostgreSQL sebagai hash SHA-256 dengan cookie `HttpOnly; SameSite=Lax; Path=/` (+ `Secure` pada HTTPS) dan perlindungan CSRF (*double-submit + server-matched* `X-SIN-CSRF`) untuk memungkinkan pencabutan instan (*kill-switch* & *cascade suspend*).
2. **API Key v2 Berstruktur Checksum & Zero-Downtime Rotation:**
   - Format baru: `sin_live_<8hex_lookup>_<48hex_csprng>_<8hex_crc32>` (`OsRng` + `crc32fast`), sambil tetap menerima kunci v1 `sin_live_<64hex>` agar tidak memutus klien lama.
   - Rotasi berbasis `key_id` mendukung *grace period* (`0–168` jam) berstatus `rotating` dengan header peringatan `X-SIN-Key-Warning`.
   - Middleware `require_api_key` menegakkan validasi checksum, *cascade* suspensi akun pemilik, IP/CIDR allowlist, *rate limit* per-kunci, dan cakupan granular per rute.
3. **Konsol Admin, Tiket Insiden, & Audit Log Imutabel (`auth_incidents`, `auth_audit_logs`):**
   - Menyediakan antarmuka web `/akun` (Portal Pengembang) dan `/admin/akses` (Konsol Admin), endpoint `/api/v1/auth/*` dan `/api/v1/admin/auth/*`, serta perintah CLI `sin auth`.
   - Pemulihan lupa sandi tetap berjalan deterministik tanpa ketergantungan wajib pada server SMTP melalui mekanisme tiket `password_recovery` dan penerbitan kode pemulihan satu kali (TTL `30` menit) oleh administrator.
   - Seluruh aktivitas keamanan dicatat pada `auth_audit_logs` dengan IP tersamarkan (`EA-02`) tanpa rahasia atau PII mentah.
4. **Kompatibilitas Mundur Penuh:**
   - Rute registrasi mandiri cepat `/api/v1/auth/keys/*` dan autentikasi env `SIN_API_KEY` tetap didukung penuh agar otomasi `sin` CLI dan integrasi eksisting tidak terputus.

## Alternatif yang Ditolak
- **JWT stateless tanpa penyimpanan sesi:** ditolak karena menghambat pencabutan instan saat akun ditangguhkan, rotasi darurat, atau *panic revoke*.
- **Ketergantungan wajib pada layanan pihak ketiga (OAuth SaaS / SMTP eksternal):** ditolak karena penerapan mandiri (*self-hosted* Coolify pemerintah daerah) wajib tetap berjalan penuh secara luring/terisolasi.
- **Menyimpan API key terenkripsi agar bisa ditampilkan ulang:** ditolak karena melanggar praktik standar industri (*show-once* + SHA-256 hash) dan memperbesar dampak jika basis data bocor.

## Dampak & Syarat Perubahan
- Skema basis data sentral PostgreSQL 16 meningkat dari 19 menjadi **24 tabel** (idempoten lewat `CREATE TABLE IF NOT EXISTS` dan `ALTER TABLE ... ADD COLUMN IF NOT EXISTS`).
- Keputusan ini dapat diperluas di fase berikutnya dengan MFA/WebAuthn (Passkey), integrasi SSO pemerintah daerah (OIDC/SAML), atau pengiriman email otomatis bila server SMTP resmi diaktifkan.
