# Pengelolaan Beban Kognitif (*Cognitive Debt*) dan Kedalaman Arsitektur

Dokumen ini merangkum praktik terbaik komunitas rekayasa perangkat lunak dan arsitektur enterprise (2025–2026) untuk menjaga agar kecepatan produksi AI Coding Agent **tidak melahirkan *cognitive debt* dan *intent debt***, serta menetapkan aturan kedalaman arsitektur FINOS CALM di repositori ini.

---

## 1. Masalah Inti di Era Coding Agent: *Cognitive Debt* & *Intent Debt*

Ketika Coding Agent dapat menghasilkan ribuan baris kode, ratusan diagram, dan puluhan dokumen dalam hitungan jam, leher botol sistem berpindah dari *kecepatan produksi* ke **kemampuan manusia mempertahankan model mental yang utuh**:

| Jenis Utang | Tempat Hidupnya | Gejala Nyata | Obat Struktural |
|---|---|---|---|
| **Technical Debt** | Kode & skema | Kopling ketat, duplikasi, bug tersembunyi | VSA (`src/features/`, `crates/`), uji unit otomatis, boundary lint |
| **Cognitive Debt** *(Margaret-Anne Storey, Team Topologies)* | Kepala manusia (arsitek/tim) | Tes lulus dan diagram banyak, tetapi arsitek tidak lagi bisa menjelaskan gambaran besar dalam 2 menit (*cognitive surrender*) | **Kedalaman bertingkat (*Progressive Disclosure* ala C4 + CALM `detailed-architecture`)** dan batas jumlah elemen per level |
| **Intent Debt** *(Martin Fowler et al.)* | Artefak & catatan keputusan | Alasan *mengapa* arsitektur dipilih hilang; agen atau orang baru kelak merombak ulang batas penting secara keliru | **ADR 1 halaman** (`docs/architecture/adr/`), label bukti, dan tautan `adrs` pada `calm timeline` |

**Cerminan pada repo ini sendiri:** Model As-Is awal ([`ssn-sdi-mempawah-as-is.architecture.json`](../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json)) memuat **25 pemeran dan 36 sistem/aset** dalam satu berkas JSON tunggal dengan lebih dari 135 diagram SVG. Itu penting sebagai inventaris lengkap kondisi lapangan, tetapi **terlalu padat untuk dipakai berpikir cepat**. Untuk arsitektur **To-Be**, pendekatan monolitik tidak boleh diulang.

---

## 2. Solusi Bawaan FINOS CALM v1.3 untuk Memecah Kedalaman (*Zoom-In*)

FINOS CALM v1.3 sudah menyediakan empat mekanisme resmi untuk menerapkan *Progressive Disclosure* ala **C4 Model (Simon Brown)** tanpa membuat diagram statis yang cepat basi:

1. **`details["detailed-architecture"]` (Hierarki L1 → L2):**
   - Pada berkas **Level 1 (Konteks / Gambaran Besar)**, satu subsistem kompleks cukup digambarkan sebagai **satu kotak `system`**, lalu properti `details.detailed-architecture` menunjuk ke berkas `.architecture.json` anak di **Level 2** (dipetakan lokal offline lewat [`architecture/url-mapping.json`](../../architecture/url-mapping.json)).
   - Arsitek melihat L1 untuk memahami keseluruhan sistem dalam 2 menit, lalu *zoom-in* ke L2 hanya pada subsistem yang sedang dikerjakan.
2. **`composed-of` & `deployed-in` + Pemetaan C4 (`@finos/calm-models/c4`):**
   - Mengelompokkan node anak ke dalam zona privasi/kontainer sehingga saat *zoom-out*, relasi detail terangkat (*edge lifting*) ke batas induknya.
3. **`flows` (Irisan Proses Bisnis):**
   - Alih-alih membaca seluruh grafik relasi sekaligus, `flows` menyorot 4–7 langkah spesifik untuk satu skenario nyata (mis. *Jawaban 12 Jam RPJMD*, *Alur Deck Narasumber*, *Alur Enklave Mikro*).
4. **`calm timeline` (`moments` + `adrs`) & `calm diff`:**
   - Memetakan evolusi **As-Is → To-Be v1 → To-Be v2**, menautkan setiap transisi langsung ke ADR penyebabnya, dan memungkinkan review cepat lewat `calm diff` alih-alih membaca ribuan baris JSON.

---

## 3. Anggaran Kognitif (*Cognitive Budget*) Repositori Ini

Seluruh arsitektur **To-Be** dan artefak baru wajib tunduk pada anggaran kognitif berikut:

| Tingkat Kedalaman | Lokasi & Bentuk | Batas Elemen (Budget) | Pengguna & Waktu Paham |
|---|---|---|---|
| **L1 — Konteks & Batas Besar** | [`architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json) | **$\le 12$ node** (aktor inti + 4 blok subsistem) | Kepala BPS, Prakom Diskominfo, Arsitek baru (**$\le 2$ menit**) |
| **L2 — Subsistem (*Zoom-In*)** | `architecture/to-be/subsystems/l2-*.architecture.json` | **$\le 12$ node** per berkas subsistem | Arsitek Sistem, Prakom/Statistisi Diskominfo, Coding Agent |
| **L3 — Implementasi Crate & Slice** | `crates/` (Rust workspace) & `src/features/` (Bun/TS) | Batas modul tegas, larangan impor lintas-slice | Pengembang & Coding Agent |
| **Memori Keputusan (*Anti-Intent Debt*)** | [`docs/architecture/adr/`](adr/README.md) | 1 halaman per keputusan besar, tertaut di `timeline.json` | Arsitek saat ini & penerus bila terjadi rotasi (`RISK-03`, `RISK-18`) |

---

## 4. Pembagian Peran Menjaga Model Mental (*Anti Cognitive Surrender*)

- **Coding Agent (`[AGENT]`):** Menyusun draf model CALM L1/L2, menjalankan `calm validate --strict` dan `calm diff`, menjaga sinkronisasi `roadmap.json`, serta menyiapkan ringkasan perubahan per PR.
- **Arsitek Sistem (`[HUMAN]`):** Memegang kendali model mental cukup dengan meninjau **4 pintu ringkas** — (1) diagram L1, (2) ADR baru, (3) `calm diff` antar-momen, dan (4) hasil `sin todo --executor human --ready` — tanpa tenggelam dalam ribuan baris JSON atau kode mekanis.

---

## 5. Daftar ADR Inti

Lihat indeks lengkap di [`docs/architecture/adr/README.md`](adr/README.md):
- [`ADR-0001`](adr/ADR-0001-arsitektur-bertingkat-calm-l1-l2.md): Arsitektur Bertingkat FINOS CALM L1 → L2 (`detailed-architecture`) untuk Menekan *Cognitive Debt*.
- [`ADR-0002`](adr/ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md): Roadmap Terstruktur (`roadmap.json`) sebagai *Single Source of Truth* dan Desain *Agent-Ready CLI*.
- [`ADR-0003`](adr/ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md): Pemisahan Cargo Workspace Rust (`sin-core`, `sin-cli`, `sin-server` dengan `laravel/rust-framework`).
