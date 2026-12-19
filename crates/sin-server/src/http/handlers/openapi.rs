use std::sync::OnceLock;

use laravel::prelude::*;
use serde_json::Value;

const OPENAPI_RAW_JSON: &str = r#"{
  "openapi": "3.1.0",
  "info": {
    "title": "Sistem Insight Nasional (SIN) — Open Data & Statistical Progress API",
    "version": "1.2.0",
    "description": "API HTTP/JSON & CSV terpadu berbasis PostgreSQL 16 SDMX+ bitemporal untuk seluruh data statistik, progres peta jalan, jadwal rilis, target makro 2015–2030, peta Wilkerstat GeoJSON, artikel/paparan, dokumen pengetahuan, dan audit kualitas data. Mendukung registrasi mandiri API key berawalan `sin_live_...` (disimpan sebagai hash SHA-256), paginasi cursor keyset (cursor, next_cursor, next_page, has_more), ekspor CSV RFC 4180 (?format=csv), batas laju bertingkat (X-RateLimit-*, Retry-After), serta respons galat RFC 9457 (application/problem+json)."
  },
  "servers": [
    { "url": "/api/v1", "description": "API v1 (Produksi & Relatif)" }
  ],
  "tags": [
    { "name": "Otentikasi & API Key", "description": "Registrasi mandiri kunci akses baca-saja (sin_live_...), cek status, rotasi, dan pencabutan instan." },
    { "name": "Dashboard Analitik & Target 2030", "description": "Laporan analitik langsung dari PostgreSQL: Kualitas Pertumbuhan, Kesejahteraan 5+1, Target Makro 2015–2030, & Resep Kebijakan." },
    { "name": "Data Statistik Inti (SDMX+)", "description": "Katalog indikator, observasi bitemporal (JSON & CSV), konteks pakar EA-04, dan jejak asal-usul W3C PROV-O." },
    { "name": "Progres, Peta Jalan, & Jadwal", "description": "Pantauan progres peta jalan statistik, kalender rilis resmi, timeline terpadu, dan kesiapan 7 dimensi data." },
    { "name": "Peta Spasial & Wilayah", "description": "Batas wilayah GeoJSON Wilkerstat 2026 (67 desa, 9 kecamatan, 1.333 sub-SLS) serta hierarki kode wilayah 10-digit." },
    { "name": "Artikel & Paparan Terpadu", "description": "Seluruh artikel kurasi statistik, grafik, daftar isi, dan struktur slide paparan dalam satu sumber." },
    { "name": "Dokumen, Kamus, & Graf", "description": "Pencarian teks penuh (FTS), dokumen regulasi/SOP, codelist resmi, kegiatan statistik, aktor, & graf relasi entitas." },
    { "name": "Kualitas Data, Audit, & Provenans", "description": "Pemeriksaan kesehatan DB, 16-poin sanity check, skor doctor, anomali forensik, kesegaran sumber, run ingesti, & artefak Bronze." },
    { "name": "Operasi & Administrasi", "description": "Endpoint tulis dan orkestrasi (khusus kunci administrator berizin write:admin) serta masukan publik." }
  ],
  "components": {
    "securitySchemes": {
      "apiKeyHeader": { "type": "apiKey", "in": "header", "name": "X-API-Key", "description": "Kunci API v2 ber-checksum CRC32 (sin_live_...) atau kunci administrator." },
      "bearerAuth": { "type": "http", "scheme": "bearer", "description": "Alternatif pengiriman kunci lewat Authorization: Bearer <API_KEY>." },
      "cookieAuth": { "type": "apiKey", "in": "cookie", "name": "sin_session", "description": "Sesi login HttpOnly untuk Portal Pengembang (/akun) dan Konsol Admin (/admin/akses). Operasi mutasi wajib header X-SIN-CSRF." }
    },
    "schemas": {
      "ProblemDetails": {
        "type": "object",
        "description": "Format galat standar RFC 9457 (application/problem+json)",
        "properties": {
          "type": { "type": "string" },
          "title": { "type": "string" },
          "status": { "type": "integer" },
          "detail": { "type": "string" },
          "instance": { "type": "string" },
          "error": { "type": "boolean" },
          "error_code": { "type": "string" }
        }
      }
    }
  },
  "paths": {
    "/auth/keys/register": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Registrasi mandiri API Key baru (read-only seluruh data statistik & progres)",
        "description": "Menerbitkan API key acak 256-bit berawalan `sin_live_...` yang hanya ditampilkan SEKALI. Server hanya menyimpan hash SHA-256.",
        "requestBody": {
          "required": true,
          "content": {
            "application/json": {
              "schema": {
                "type": "object",
                "required": ["app_name", "organization", "purpose"],
                "properties": {
                  "app_name": { "type": "string", "example": "Dashboard Riset Ekonomi" },
                  "organization": { "type": "string", "example": "Universitas / OPD / Media" },
                  "purpose": { "type": "string", "example": "Analisis tren makro dan kemiskinan daerah" },
                  "contact_email": { "type": "string", "example": "tim@instansi.go.id" },
                  "scopes": { "type": "array", "items": { "type": "string" }, "example": ["read:all"] },
                  "expires_in_days": { "type": "integer", "default": 365, "minimum": 7, "maximum": 730 }
                }
              }
            }
          }
        },
        "responses": { "201": { "description": "API key berhasil diterbitkan (tampil sekali)" }, "400": { "description": "Validasi gagal" }, "429": { "description": "Batas registrasi terlampaui" } }
      }
    },
    "/auth/keys/me": {
      "get": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Lihat metadata, masa berlaku, cakupan, dan jumlah pemakaian API key aktif Anda",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Metadata kunci aktif" }, "401": { "description": "Kunci tidak valid" } }
      }
    },
    "/auth/keys/rotate": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Rotasi API key Anda: mencabut kunci lama dan menerbitkan kunci baru secara atomik",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "201": { "description": "Kunci baru diterbitkan (tampil sekali)" } }
      }
    },
    "/auth/keys/revoke": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Cabut (killswitch) API key aktif Anda seketika bila bocor atau tidak dipakai lagi",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Kunci berhasil dicabut" } }
      }
    },
    "/auth/keys": {
      "get": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Daftar metadata seluruh API key terdaftar (khusus administrator, tanpa rahasia/email)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar kunci" }, "403": { "description": "Khusus administrator" } }
      }
    },
    "/auth/keys/{key_id}/revoke": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Cabut API key tertentu secara darurat (khusus administrator)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [{ "name": "key_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Kunci dicabut" } }
      }
    },
    "/auth/register": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Daftar akun pengembang (Argon2id + kebijakan sandi NIST SP 800-63B)",
        "responses": { "201": { "description": "Akun terdaftar (dan sesi aktif bila mode open)" }, "400": { "description": "Validasi gagal" } }
      }
    },
    "/auth/login": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Masuk dengan email & sandi (cookie HttpOnly sin_session + sin_csrf)",
        "responses": { "200": { "description": "Berhasil masuk" }, "401": { "description": "Kredensial tidak valid atau akun terkunci" } }
      }
    },
    "/auth/logout": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Keluar dan cabut sesi aktif di PostgreSQL",
        "responses": { "200": { "description": "Sesi dicabut" } }
      }
    },
    "/auth/me": {
      "get": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Status sesi pengguna aktif beserta csrf_token",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Status autentikasi" } }
      }
    },
    "/auth/sessions": {
      "get": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Daftar sesi perangkat aktif milik akun saat ini",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Daftar sesi" } }
      }
    },
    "/auth/sessions/{session_id}": {
      "delete": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Cabut satu sesi perangkat aktif (wajib X-SIN-CSRF)",
        "security": [{ "cookieAuth": [] }],
        "parameters": [{ "name": "session_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Sesi dicabut" } }
      }
    },
    "/auth/sessions/revoke-all": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Keluar dari seluruh perangkat (wajib X-SIN-CSRF)",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Semua sesi dicabut" } }
      }
    },
    "/auth/password/change": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Ganti kata sandi dan cabut seluruh sesi perangkat lain",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Sandi diperbarui" } }
      }
    },
    "/auth/password-reset/request": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Minta kode pemulihan sandi satu kali (anti-enumeration, membuat tiket admin)",
        "responses": { "200": { "description": "Permintaan dicatat" } }
      }
    },
    "/auth/password-reset/confirm": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Gunakan kode pemulihan satu kali (sinrec_...) untuk menyetel sandi baru",
        "responses": { "200": { "description": "Sandi berhasil direset" } }
      }
    },
    "/auth/diagnose": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Diagnosis struktur, checksum CRC32, dan status hidup API key",
        "responses": { "200": { "description": "Laporan diagnosis kunci" } }
      }
    },
    "/auth/account/keys": {
      "get": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Daftar API key milik akun aktif",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Daftar kunci pengguna" } }
      },
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Terbitkan API key v2 baru terikat akun (kuota, scope, IP allowlist)",
        "security": [{ "cookieAuth": [] }],
        "responses": { "201": { "description": "Kunci diterbitkan (tampil sekali)" } }
      }
    },
    "/auth/account/keys/{key_id}/rotate": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Rotasi kunci berbasis key_id dengan grace period 0–168 jam",
        "security": [{ "cookieAuth": [] }],
        "parameters": [{ "name": "key_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "201": { "description": "Kunci baru diterbitkan" } }
      }
    },
    "/auth/account/keys/{key_id}/revoke": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Cabut satu kunci milik akun aktif",
        "security": [{ "cookieAuth": [] }],
        "parameters": [{ "name": "key_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Kunci dicabut" } }
      }
    },
    "/auth/account/panic-revoke": {
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Tombol panik: cabut seluruh kunci & sesi aktif akun seketika",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Semua kunci & sesi dicabut" } }
      }
    },
    "/auth/incidents": {
      "get": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Daftar tiket insiden/banding milik akun aktif",
        "security": [{ "cookieAuth": [] }],
        "responses": { "200": { "description": "Daftar tiket" } }
      },
      "post": {
        "tags": ["Otentikasi & API Key"],
        "summary": "Kirim laporan kunci bocor, kenaikan kuota, banding suspensi, atau kendala teknis",
        "responses": { "201": { "description": "Tiket dibuat" } }
      }
    },
    "/admin/auth/overview": {
      "get": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Ringkasan KPI akun, sesi, API key, insiden, dan audit log (admin/operator)",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "responses": { "200": { "description": "Ringkasan KPI admin" } }
      }
    },
    "/admin/auth/users": {
      "get": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Daftar pengguna terdaftar (filter status & pencarian)",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "responses": { "200": { "description": "Daftar pengguna" } }
      }
    },
    "/admin/auth/users/{user_id}": {
      "patch": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Ubah status (active/suspended/deactivated), peran, atau kuota kunci pengguna",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "user_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Pengguna diperbarui" } }
      }
    },
    "/admin/auth/users/{user_id}/unlock": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Buka kunci lockout login akun pengguna",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "user_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Akun dibuka" } }
      }
    },
    "/admin/auth/users/{user_id}/recovery-token": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Terbitkan kode pemulihan sandi satu kali (TTL 30 menit)",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "user_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "201": { "description": "Kode pemulihan diterbitkan" } }
      }
    },
    "/admin/auth/users/{user_id}/revoke-all": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Cabut paksa seluruh API key dan sesi pengguna",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "user_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Seluruh kunci & sesi dicabut" } }
      }
    },
    "/admin/auth/keys": {
      "get": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Daftar seluruh API key dengan filter status, pemilik, & pencarian",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "responses": { "200": { "description": "Daftar kunci" } }
      }
    },
    "/admin/auth/keys/{key_id}": {
      "patch": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Ubah batas laju, scope, IP allowlist, atau masa berlaku kunci",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "key_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Kunci diperbarui" } }
      }
    },
    "/admin/auth/keys/{key_id}/revoke": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Cabut darurat API key oleh administrator",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "key_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Kunci dicabut" } }
      }
    },
    "/admin/auth/incidents": {
      "get": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Daftar seluruh tiket insiden/banding/pemulihan",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "responses": { "200": { "description": "Daftar tiket" } }
      }
    },
    "/admin/auth/incidents/{incident_id}": {
      "patch": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Perbarui status dan catatan resolusi tiket insiden",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [{ "name": "incident_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Tiket diperbarui" } }
      }
    },
    "/admin/auth/audit-logs": {
      "get": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Jejak audit keamanan imutabel (IP disamarkan, bebas rahasia/PII)",
        "security": [{ "cookieAuth": [] }, { "apiKeyHeader": [] }],
        "responses": { "200": { "description": "Daftar audit log" } }
      }
    },
    "/health": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Status hidup layanan, kapabilitas mesin, dan konfigurasi autentikasi",
        "responses": { "200": { "description": "Layanan sehat" } }
      }
    },
    "/openapi.json": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Spesifikasi OpenAPI 3.1.0 terbaca mesin untuk seluruh endpoint",
        "responses": { "200": { "description": "Dokumen OpenAPI 3.1 JSON" } }
      }
    },
    "/taxonomy": {
      "get": {
        "tags": ["Progres, Peta Jalan, & Jadwal"],
        "summary": "Taksonomi kanonis peran pengguna, jendela kalender, dan kategori masukan",
        "responses": { "200": { "description": "Daftar taksonomi resmi" } }
      }
    },
    "/architecture": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Model arsitektur FINOS CALM (AS-IS, TO-BE L1/L2, & Timeline)",
        "responses": { "200": { "description": "Laporan model CALM" } }
      }
    },
    "/governance": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Governance-as-Code NIST OSCAL 1.1.3: 38 Indikator EPSS (B-365 = 2,90) x UU 28/2026 SDI x Gerbang Anggaran & 23 OPD",
        "responses": { "200": { "description": "Laporan evaluasi tata kelola EPSS-UU 28/2026" } }
      }
    },
    "/growth-quality": {
      "get": {
        "tags": ["Dashboard Analitik & Target 2030"],
        "summary": "Laporan Kualitas Pertumbuhan Ekonomi (Indonesia Nasional & Kab. Mempawah) + histori panjang sinyal eksternal & Target Makro 2030",
        "responses": { "200": { "description": "Laporan kualitas pertumbuhan live PostgreSQL" } }
      }
    },
    "/welfare": {
      "get": {
        "tags": ["Dashboard Analitik & Target 2030"],
        "summary": "Dashboard 5+1 Kesejahteraan Warga (SP2KP harian, DTSEN Desil 1 67 desa + 14 kab/kota Kalbar, BMKG 9 kec, & Target 2030)",
        "responses": { "200": { "description": "Laporan kesejahteraan live PostgreSQL" } }
      }
    },
    "/macro-targets": {
      "get": {
        "tags": ["Dashboard Analitik & Target 2030"],
        "summary": "Pelacak 6 Target Indikator Makro Kab. Mempawah 2015–2030 (IPM, Kemiskinan, TPT, Pertumbuhan Ekonomi, Rasio Gini, PDRB/Kapita)",
        "responses": { "200": { "description": "Lintasan realisasi BPS vs target RPJMD/RKPD 2030" } }
      }
    },
    "/policy-brief": {
      "get": {
        "tags": ["Dashboard Analitik & Target 2030"],
        "summary": "5 Resep Kebijakan Kesejahteraan berbahasa warga dan struktur paparan 9 slide",
        "responses": { "200": { "description": "Ringkasan kebijakan & slide JSON" } }
      }
    },
    "/articles": {
      "get": {
        "tags": ["Artikel & Paparan Terpadu"],
        "summary": "Katalog seluruh artikel analitik & bahan paparan terkurasi",
        "responses": { "200": { "description": "Daftar kartu artikel editorial" } }
      }
    },
    "/articles/{slug}": {
      "get": {
        "tags": ["Artikel & Paparan Terpadu"],
        "summary": "Isi lengkap 1 artikel terpadu: grafik SVG, daftar isi, bagian terstruktur, & slide paparan",
        "parameters": [{ "name": "slug", "in": "path", "required": true, "schema": { "type": "string", "example": "ringkasan-eksekutif-pimpinan" } }],
        "responses": { "200": { "description": "Objek artikel & slide terpadu" }, "404": { "description": "Artikel tidak ditemukan" } }
      }
    },
    "/geo/mempawah/desa": {
      "get": {
        "tags": ["Peta Spasial & Wilayah"],
        "summary": "GeoJSON Wilkerstat 2026 seluruh 67 desa/kelurahan Kab. Mempawah + muatan KK & usaha (cache 24 jam)",
        "responses": { "200": { "description": "GeoJSON FeatureCollection 67 desa" } }
      }
    },
    "/geo/mempawah/kec": {
      "get": {
        "tags": ["Peta Spasial & Wilayah"],
        "summary": "GeoJSON Wilkerstat 2026 seluruh 9 kecamatan Kab. Mempawah (cache 24 jam)",
        "responses": { "200": { "description": "GeoJSON FeatureCollection 9 kecamatan" } }
      }
    },
    "/geo/mempawah/sls": {
      "get": {
        "tags": ["Peta Spasial & Wilayah"],
        "summary": "Poligon Sub-SLS/RT on-demand O(1) untuk 1 desa (dari 1.333 SLS Wilkerstat 2026)",
        "parameters": [{ "name": "iddesa", "in": "query", "required": true, "schema": { "type": "string", "example": "6104101002" } }],
        "responses": { "200": { "description": "GeoJSON FeatureCollection SLS desa" }, "400": { "description": "Parameter iddesa tidak valid" } }
      }
    },
    "/indicators": {
      "get": {
        "tags": ["Data Statistik Inti (SDMX+)"],
        "summary": "Temukan seluruh indikator statistik di PostgreSQL dengan paginasi cursor keyset",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "q", "in": "query", "schema": { "type": "string" }, "description": "Kata kunci nama/kode indikator" },
          { "name": "prefix", "in": "query", "schema": { "type": "string" }, "description": "Awalaan kanal (bps., djpk., dtsen., sp2kp., fx., comm., climate., wb., nat.)" },
          { "name": "area", "in": "query", "schema": { "type": "string" }, "description": "Kode wilayah (0000, 6100, 6104, 6104101002)" },
          { "name": "tier", "in": "query", "schema": { "type": "string" } },
          { "name": "collector", "in": "query", "schema": { "type": "string" } },
          { "name": "unit", "in": "query", "schema": { "type": "string" } },
          { "name": "include", "in": "query", "schema": { "type": "string", "enum": ["stats"] } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 50, "maximum": 200 } },
          { "name": "cursor", "in": "query", "schema": { "type": "string" } }
        ],
        "responses": { "200": { "description": "Daftar indikator berpaginasi cursor" } }
      }
    },
    "/indicators/{indicator_id}": {
      "get": {
        "tags": ["Data Statistik Inti (SDMX+)"],
        "summary": "Skema indikator, rentang tahun & wilayah, kunci dimensi JSONB, dan contoh baris (?include=sample)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "indicator_id", "in": "path", "required": true, "schema": { "type": "string", "example": "bps.ipm" } },
          { "name": "include", "in": "query", "schema": { "type": "string", "enum": ["sample"] } }
        ],
        "responses": { "200": { "description": "Detail skema indikator" } }
      }
    },
    "/observations": {
      "get": {
        "tags": ["Data Statistik Inti (SDMX+)"],
        "summary": "Kueri universal seluruh observasi statistik SDMX+ (JSON atau ?format=csv RFC 4180, bitemporal AS-OF, filter JSONB)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "indicator", "in": "query", "schema": { "type": "string", "example": "bps.ipm" } },
          { "name": "prefix", "in": "query", "schema": { "type": "string", "example": "dtsen." } },
          { "name": "q", "in": "query", "schema": { "type": "string" } },
          { "name": "area", "in": "query", "schema": { "type": "string", "example": "6104" } },
          { "name": "tier", "in": "query", "schema": { "type": "string" } },
          { "name": "period", "in": "query", "schema": { "type": "string" } },
          { "name": "period_from", "in": "query", "schema": { "type": "string" } },
          { "name": "period_to", "in": "query", "schema": { "type": "string" } },
          { "name": "collector", "in": "query", "schema": { "type": "string" } },
          { "name": "activity", "in": "query", "schema": { "type": "string" } },
          { "name": "run_id", "in": "query", "schema": { "type": "string" } },
          { "name": "status", "in": "query", "schema": { "type": "string" } },
          { "name": "dim_json", "in": "query", "schema": { "type": "string" } },
          { "name": "attr_json", "in": "query", "schema": { "type": "string" } },
          { "name": "facet_json", "in": "query", "schema": { "type": "string" } },
          { "name": "as_of", "in": "query", "schema": { "type": "string", "format": "date-time" } },
          { "name": "include_history", "in": "query", "schema": { "type": "boolean", "default": false } },
          { "name": "exclude_flagged", "in": "query", "schema": { "type": "boolean", "default": false } },
          { "name": "flag", "in": "query", "schema": { "type": "string" } },
          { "name": "with_context", "in": "query", "schema": { "type": "boolean", "default": true } },
          { "name": "with_quality", "in": "query", "schema": { "type": "boolean", "default": true } },
          { "name": "format", "in": "query", "schema": { "type": "string", "enum": ["json", "csv"], "default": "json" }, "description": "Pilih csv untuk unduhan langsung Excel/R/Python" },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 100, "maximum": 500 } },
          { "name": "cursor", "in": "query", "schema": { "type": "string" } }
        ],
        "responses": { "200": { "description": "Data observasi JSON atau CSV" } }
      }
    },
    "/trace/{obs_id}": {
      "get": {
        "tags": ["Data Statistik Inti (SDMX+)"],
        "summary": "Jejak asal-usul penuh W3C PROV-O untuk 1 observasi hingga artefak Bronze SHA-256",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [{ "name": "obs_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Jejak provenans lengkap" } }
      }
    },
    "/contexts": {
      "get": {
        "tags": ["Data Statistik Inti (SDMX+)"],
        "summary": "Anotasi konteks kualitatif pakar (EA-04) yang mendampingi angka statistik",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "indicator", "in": "query", "schema": { "type": "string" } },
          { "name": "area", "in": "query", "schema": { "type": "string" } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 100 } }
        ],
        "responses": { "200": { "description": "Daftar konteks pakar" } }
      }
    },
    "/jurisdictions": {
      "get": {
        "tags": ["Peta Spasial & Wilayah"],
        "summary": "Pemetaan bitemporal kewenangan Satker (DATA_PROVIDER) terhadap Wilayah (REF_AREA)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "area", "in": "query", "schema": { "type": "string" } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 100 } }
        ],
        "responses": { "200": { "description": "Daftar pemetaan kewenangan wilayah" } }
      }
    },
    "/todos": {
      "get": {
        "tags": ["Progres, Peta Jalan, & Jadwal"],
        "summary": "Seluruh progres item Peta Jalan statistik (manusia, agen, & hibrida) beserta status dependensi",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "executor", "in": "query", "schema": { "type": "string", "enum": ["all", "human", "agent", "hybrid"] } },
          { "name": "ready", "in": "query", "schema": { "type": "boolean" } },
          { "name": "wave", "in": "query", "schema": { "type": "string" } },
          { "name": "priority_tier", "in": "query", "schema": { "type": "string" } },
          { "name": "role", "in": "query", "schema": { "type": "string" } },
          { "name": "include_done", "in": "query", "schema": { "type": "boolean", "default": true } },
          { "name": "include_deferred", "in": "query", "schema": { "type": "boolean" } }
        ],
        "responses": { "200": { "description": "Daftar item progres peta jalan" } }
      }
    },
    "/calendar": {
      "get": {
        "tags": ["Progres, Peta Jalan, & Jadwal"],
        "summary": "41 jadwal resmi rilis statistik, perencanaan RPJMD/RKPD/APBDes, & siklus rutin",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "role", "in": "query", "schema": { "type": "string" } },
          { "name": "category", "in": "query", "schema": { "type": "string" } },
          { "name": "window", "in": "query", "schema": { "type": "string" } },
          { "name": "needs_confirmation", "in": "query", "schema": { "type": "boolean" } }
        ],
        "responses": { "200": { "description": "Daftar jadwal resmi terverifikasi" } }
      }
    },
    "/timeline": {
      "get": {
        "tags": ["Progres, Peta Jalan, & Jadwal"],
        "summary": "Timeline terpadu menggabungkan jadwal rilis resmi dan progres peta jalan statistik",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "role", "in": "query", "schema": { "type": "string" } },
          { "name": "source", "in": "query", "schema": { "type": "string" } },
          { "name": "label", "in": "query", "schema": { "type": "string" } },
          { "name": "include_done", "in": "query", "schema": { "type": "boolean" } }
        ],
        "responses": { "200": { "description": "Daftar timeline terpadu" } }
      }
    },
    "/diversity": {
      "get": {
        "tags": ["Progres, Peta Jalan, & Jadwal"],
        "summary": "Audit kesiapan 7 dimensi data statistik (26 target RPJMD, 23 OPD, 67 desa, DSSD, & kanal sumber)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "focus", "in": "query", "schema": { "type": "string", "default": "all" } },
          { "name": "with_db", "in": "query", "schema": { "type": "boolean", "default": true } }
        ],
        "responses": { "200": { "description": "Laporan kesiapan & celah data 7 dimensi" } }
      }
    },
    "/documents": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Daftar regulasi, publikasi BPS, SOP, & transkrip terindeks dengan paginasi cursor",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar dokumen pengetahuan" } }
      }
    },
    "/documents/{doc_id}": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Metadata 1 dokumen beserta potongan teks penuh (?include=chunks)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "doc_id", "in": "path", "required": true, "schema": { "type": "string" } },
          { "name": "include", "in": "query", "schema": { "type": "string", "enum": ["chunks"] } }
        ],
        "responses": { "200": { "description": "Detail dokumen & potongan teks" } }
      }
    },
    "/search": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Pencarian teks penuh PostgreSQL (tsvector GIN) lintas dokumen regulasi dan konteks pakar",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "q", "in": "query", "required": true, "schema": { "type": "string", "example": "RPJMD kemiskinan" } },
          { "name": "tier", "in": "query", "schema": { "type": "string" } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 20 } }
        ],
        "responses": { "200": { "description": "Hasil pencarian teks penuh" } }
      }
    },
    "/codelists": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Kamus klasifikasi resmi KBKI, COICOP, Wilkerstat, SIPD, & EPSS",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Entri codelist resmi" } }
      }
    },
    "/activities": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Daftar kegiatan statistik (ROMANTIK / ARC / GSBPM) beserta jumlah artefak",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar kegiatan statistik" } }
      }
    },
    "/actors": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Daftar instansi produsen data & walidata lintas 6 tingkat tata kelola",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar aktor produsen data" } }
      }
    },
    "/geo": {
      "get": {
        "tags": ["Peta Spasial & Wilayah"],
        "summary": "Hierarki unit wilayah temporal 10-digit (crosswalk Kemendagri ↔ BPS + alias pemekaran)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "parent", "in": "query", "schema": { "type": "string", "example": "geo-6104" } },
          { "name": "tier", "in": "query", "schema": { "type": "string", "enum": ["provinsi", "kabkot", "kecamatan", "desa"] } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 100 } }
        ],
        "responses": { "200": { "description": "Unit wilayah temporal" } }
      }
    },
    "/graph": {
      "get": {
        "tags": ["Dokumen, Kamus, & Graf"],
        "summary": "Telusuri graf relasi lintas entitas (RPJMD ↔ APBD ↔ OPD ↔ Desa ↔ Indikator)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "node", "in": "query", "schema": { "type": "string" } },
          { "name": "relation", "in": "query", "schema": { "type": "string" } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 50 } }
        ],
        "responses": { "200": { "description": "Tautan graf pengetahuan" } }
      }
    },
    "/runs": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Log eksekusi ingesti data terbaru beserta status baris masuk & ditolak",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar eksekusi ingesti" } }
      }
    },
    "/artifacts": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Daftar artefak mentah Bronze immutable ber-SHA256",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar artefak Bronze" } }
      }
    },
    "/artifacts/{artifact_id}": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Detail 1 artefak Bronze beserta URI sumber dan SHA-256",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [{ "name": "artifact_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Detail artefak Bronze" } }
      }
    },
    "/sources/freshness": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Status kesegaran (watermark), ETag, dan kelas siklus hidup tiap sumber data otomatis",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Laporan kesegaran sumber" } }
      }
    },
    "/sources/completeness": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Audit kelengkapan lintas tahun tiap keluarga sumber data",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Laporan kelengkapan sumber" } }
      }
    },
    "/quality": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Laporan validasi kualitas GSBPM & kepatuhan indikator EPSS",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Laporan kualitas GSBPM/EPSS" } }
      }
    },
    "/doctor": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Skor pemeriksaan otomatis kesehatan & integritas data statistik (29 cek)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Laporan sin doctor" } }
      }
    },
    "/anomalies": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Triase anomali statistik forensik (outlier Hidiroglou-Berthelot, batas persen, titik ribuan)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [
          { "name": "flag", "in": "query", "schema": { "type": "string" } },
          { "name": "area", "in": "query", "schema": { "type": "string" } },
          { "name": "indicator", "in": "query", "schema": { "type": "string" } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 50 } }
        ],
        "responses": { "200": { "description": "Laporan triase anomali" } }
      }
    },
    "/db/health": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Status kesehatan PostgreSQL 16 v2, tabel inti, dan indeks GIN/bitemporal",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Laporan kesehatan database" } }
      }
    },
    "/db/sanity": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Verifikasi 16-poin NO-DUMMY, pagar privasi EA-02, dan keutuhan provenans",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Laporan 16-poin sanity check" } }
      }
    },
    "/db/tables": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Jumlah baris dan contoh sampel seluruh tabel database sentral",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Ringkasan tabel database" } }
      }
    },
    "/feedback": {
      "get": {
        "tags": ["Kualitas Data, Audit, & Provenans"],
        "summary": "Daftar masukan & konfirmasi lapangan per artikel/paparan",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Daftar masukan editorial" } }
      }
    },
    "/public/feedback": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Kirim konfirmasi atau koreksi lapangan publik (tanpa login, pagar anti-PII EA-02)",
        "responses": { "201": { "description": "Masukan tersimpan" } }
      }
    },
    "/graph/links": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Tambah/perbarui tautan graf pengetahuan (khusus administrator, mendukung Idempotency-Key)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "201": { "description": "Tautan tersimpan" }, "403": { "description": "Khusus administrator" } }
      }
    },
    "/ingest/dispatch": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Picu pekerjaan ingesti/sinkronisasi data (khusus administrator, mendukung Idempotency-Key)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Ingesti diproses" }, "403": { "description": "Khusus administrator" } }
      }
    },
    "/doctor/fix": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Jalankan perbaikan otomatis temuan doctor (khusus administrator)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Hasil perbaikan" }, "403": { "description": "Khusus administrator" } }
      }
    },
    "/sources/check": {
      "post": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Cek pembaruan upstream seluruh sumber data (khusus administrator)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "responses": { "200": { "description": "Hasil cek sumber" }, "403": { "description": "Khusus administrator" } }
      }
    },
    "/feedback/{feedback_id}": {
      "patch": {
        "tags": ["Operasi & Administrasi"],
        "summary": "Tandai masukan lapangan sebagai selesai/ditindaklanjuti (khusus administrator)",
        "security": [{ "apiKeyHeader": [] }, { "bearerAuth": [] }],
        "parameters": [{ "name": "feedback_id", "in": "path", "required": true, "schema": { "type": "string" } }],
        "responses": { "200": { "description": "Status diperbarui" }, "403": { "description": "Khusus administrator" } }
      }
    }
  }
}"#;

/// GET /api/v1/openapi.json — Public machine-readable OpenAPI 3.1.0 contract covering 100% of SIN endpoints.
pub async fn openapi_spec() -> Json<Value> {
    static CACHED: OnceLock<Value> = OnceLock::new();
    let spec = CACHED.get_or_init(|| {
        serde_json::from_str(OPENAPI_RAW_JSON).expect("OPENAPI_RAW_JSON must be valid JSON")
    });
    Json(spec.clone())
}
