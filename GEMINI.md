# GEMINI.md — Sistem Insight Nasional

> **Aturan Portabilitas:** Dokumen ini bersifat *self-contained* di dalam repositori. Dilarang mencantumkan path mesin lokal di luar repositori ini maupun kredensial/API key apa pun.

---

## 1. Misi & Formula Inti Sistem

Repositori ini adalah pusat arsitektur dan rekayasa bagi **Sistem Insight Nasional** — sistem berbasis AI Coding Agent yang memanfaatkan **Sistem Statistik Nasional (SSN)** dan **Satu Data Indonesia (SDI)** lintas tingkatan (**Nasional -> Provinsi -> Kabupaten/Kota -> OPD/Dinas -> Desa/Kelurahan**) dengan **tujuan besar menghadirkan kesejahteraan yang benar-benar terasa warga di tingkat mikro**. Angka makro (kemiskinan, pengangguran, PDRB, IPM, stunting) serta skor evaluasi tata kelola (**EPSS/IPS**, **TPSS**) bukanlah tujuan akhir, melainkan **cermin dan efek samping terukur** dari tepat sasarannya program/anggaran pemerintah.

**Studi Kasus Awal:** **Kabupaten Mempawah** (`Kemendagri: 61.02` | `BPS: 6104`), Provinsi Kalimantan Barat (`61` / `6100`), dipimpin Arsitek Sistem dari **BPS Kabupaten Mempawah** (Koordinator Pembinaan Statistik Sektoral 2027), agar program/anggaran terbatas OPD tepat sasaran dan manfaat datanya memicu perbaikan kualitas data hulu secara alami.

**Formula Inti:**
```text
SDMX & WebAPI BPS + Portal Satu Data (CKAN) + Konteks Pakar Lapangan + Guardrails FINOS CALM + Coding Agent
    ──► Insight Actionable Terpercaya + Umpan Balik Perbaikan Proses Bisnis Statistik (GSBPM / EPSS)
```

---

## 2. Tata Kelola Konteks & Fleksibilitas Pemeran

1. **Single Source of Truth Konteks:** Seluruh regulasi, hasil ekstraksi PDF/scanned PDF, slide pelatihan, transkrip video, hasil riset API, dan catatan pakar lapangan dikelola di [`docs/references/`](docs/references/README.md).
2. **Ketahanan Terhadap Perubahan Wilayah & Kelembagaan:**
   - Pemekaran wilayah (provinsi/kabkot/kecamatan/desa baru), perubahan nomenklatur dinas/kecamatan (contoh: *Kec. Siantan -> Kec. Jongkat*, *Bappeda -> Bapperida*), maupun perubahan kelembagaan tingkat nasional (mis. melalui **RUU Statistik**) **tidak boleh mematahkan struktur folder maupun ID arsitektur**.
   - Semua referensi dan model arsitektur wajib memakai `entity_id` kanonis dari [`docs/references/00-index/actor-registry.json`](docs/references/00-index/actor-registry.json), bukan nama tampilan yang bersifat temporal.
3. **Invarian Wajib Setiap Ada Konteks atau Dokumen Baru:**
   - Tempatkan di tier yang tepat pada `docs/references/` (maksimal `25 MB` per file; setiap PDF di `raw/` wajib punya ekstraksi `.txt`/`.md` non-kosong) dan catat ke [`context-source-catalog.md`](docs/references/00-index/context-source-catalog.md).
   - Jika memunculkan pemeran/nomenklatur baru, alur/kontrol baru, atau mengubah status pekerjaan, perbarui [`actor-registry.json`](docs/references/00-index/actor-registry.json), model CALM `architecture/` (node `actor` wajib berakhiran `(<entity_id>)`), [`docs/roadmap/`](docs/roadmap/README.md), dan [`README.md`](README.md), lalu jalankan checklist di [`.agents/skills/repo-governance/SKILL.md`](.agents/skills/repo-governance/SKILL.md).

---

## 3. Guardrails Arsitektur-sebagai-Kode (FINOS CALM)

Sebelum menulis atau mengubah kode implementasi layanan/konektor apa pun, coding agent **WAJIB**:
1. Membaca Prinsip Arsitektur Enterprise (`EA-01`–`EA-10`) di [`docs/architecture/01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md) dan Register Risiko Tingkat Tinggi (`RISK-01`–`RISK-19`) di [`docs/architecture/02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md).
2. Membaca definisi skill dan prompt resmi di `.agents/skills/calm/SKILL.md` (atau `.claude/skills/calm/SKILL.md`).
3. Memeriksa model arsitektur berjalan di `architecture/` (As-Is lengkap: `architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json`) serta merancang perubahan pada model CALM (node, interface, relationship, flow, control, timeline) terlebih dahulu.
4. Menjalankan verifikasi wajib (**Exit Gate**):
   - `bun run calm:validate` (harus lulus tanpa error maupun warning pada mode `--strict`).
   - `bun run calm:docify` untuk menjaga dokumentasi arsitektur tetap sinkron dengan model JSON.
   - `bun run check:all` (menjalankan `calm:validate` + audit anti-drift roadmap/tautan/referensi/portabilitas sesuai `.agents/skills/repo-governance/SKILL.md`).

---

## 4. Arsitektur Implementasi Kode (Ketika Fase Coding Dimulai)

- **Gaya Arsitektur:** **Vertical Slice Architecture (VSA)** + **SOLID** + **Enterprise Integration Patterns (EIP)** di bawah `src/features/<slice_name>/` (untuk konektor CKAN, adaptor WebAPI BPS/SDMX, normalizer tabular, injeksi konteks pakar, dan generator insight).
- **Batas Antar-Slice:** Impor silang langsung antar-slice dilarang; komunikasi antar-slice hanya melalui Domain Events / Message Bus / Shared Core Contracts.
- **Runtime & Keamanan:**
  - Gunakan **Bun** (`bun install`, `bun run ...`, `bun test`) untuk slice & governance, serta **Rust** (`cargo test --workspace`) + **PostgreSQL 16 (`JSONB` + GIN)** untuk `crates/` (`sin-core`, `sin-cli`, `sin-server` berbasis `laravel/rust-framework`).
  - Dilarang menyematkan `BPS_WEBAPI_KEY` atau kredensial lain ke dalam repositori; gunakan *environment variable* / secret manager saat runtime.
  - Dilarang mem-bypass WAF/anti-bot pada portal HTML (seperti JDIH atau halaman web CKAN); selalu gunakan endpoint JSON resmi atau dokumen terkurasi dari operator manusia.

---

## 5. Peta Jalan Implementasi Bernomor (*Numbered Roadmap*)

Perjalanan sistem ini dikelola melalui fase-fase bernomor di **[`docs/roadmap/README.md`](docs/roadmap/README.md)** (dirancang skalabel hingga ratusan fase `PH-0001`..`PH-0100+`).
Setiap fase memisahkan secara eksplisit peran eksekutor:
- **`[HUMAN]`** — Pekerjaan koordinasi antar-manusia, kebijakan, pengumpulan dokumen fisik/internal, wawancara pakar, pembinaan OPD, dan validasi keputusan.
- **`[AGENT]`** — Pekerjaan otonom coding agent: ekstraksi dokumen, audit API, pemodelan CALM, penulisan konektor/test, normalisasi data, dan sintesis draf insight.
- **`[HYBRID]`** — Kolaborasi manusia (memberi konteks pakar & sign-off) + coding agent (kompilasi analisis & verifikasi bukti).

---

## 6. Strategi Tingkat Tinggi: Makro ↔ Intervensi Mikro (`SE2026` & `DTSEN`)

Untuk mencapai tujuan akhir sistem (mengubah data menjadi kebijakan terukur & menaikkan maturitas statistik daerah), eksekusi mengikat **4 pilar strategis**:
1. **Eksekusi Dua-Kecepatan:** Coding agent menuntaskan komponen otonom (CALM, VSA, WebAPI/CKAN/DJPK, agregat Wilkerstat `2026_1`) tanpa menganggur menunggu jalur kerja sama manusia/produk hukum.
2. **Resolusi Ganda (Makro Indikator ↔ Mikro `SE2026` & `DTSEN`):** Masalah makro daerah (26 target RPJMD, WebAPI BPS, 426 dataset CKAN, APBD/DJPK) diturunkan lewat jembatan spasial **Wilkerstat `2026_1` (`1.333` SLS, `67` Desa, `9` Kec)** menuju **intervensi mikro**: klaster usaha/NIB/halal/BPOM/tenaga kerja dari **`SE2026`** (data level kabupaten dipegang internal BPS Mempawah) dan kerentanan sosial/pengangguran/`stunting` dari **`DTSEN`** (`Inpres 4/2025`).
3. **Enklave Privasi & Guardrail Metodologi:** Kueri mikro `SE2026`/`DTSEN` hanya berjalan di zona internal BPS ber-NDA (`UU 16/1997` & `UU 27/2022 PDP`); repositori & insight lintas-OPD hanya menerima agregat teranonimisasi/berambang sel + lolos uji `RSE` & konteks pakar (lihat [`aset-mikro-se2026-dan-dtsen-mempawah.md`](docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/aset-mikro-se2026-dan-dtsen-mempawah.md)).
4. **Flywheel Pembuktian Nilai:** Pilot *Lokus Emas 2028* (`BPKAD`, `DPMPTSPKUKM`) & OPD kunci membuktikan manfaat nyata data sektoral, sekaligus menghasilkan eviden langsung bagi indikator lemah **EPSS/IPS** & **TPSS**.

---

## 7. Prinsip *Sekali Dayung, Dua-Tiga Pulau Terlampaui* (Hibrida, Anggaran Serendah Mungkin)

Setiap fase roadmap, slice kode, dan keluaran insight **wajib** memenuhi (rincian: `EA-09`, peta: [`peta-kegiatan-rutin-tunggangan.md`](docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md)):
1. **Tunggangi, jangan tambah:** menempel pada kegiatan yang sudah wajib, berjadwal, dan berpenyelenggara (rapat TPID, Renja/Musrenbang, LPPD/LKPJ, pembinaan PSS/EPSS, Forum SDI). Dilarang: portal/aplikasi baru, rapat khusus, form input baru bagi OPD, dan konektor penuh tanpa konsumen bertenggat.
2. **Satu keluaran, minimal dua sasaran:** IPS/EPSS, TPSS, target RPJMD, inflasi/TPID, LPPD/LKPJ, `SE2026`/`DTSEN`.
3. **Hibrida termurah:** `[AGENT]` menyiapkan data, hitungan, draf, dan guardrail; `[HUMAN]` hanya memvalidasi dan membawa ke rapat yang sudah terjadwal (target `<= 1` jam review per OPD per siklus, belum terukur).
4. **Gerbang masuk:** setiap fase/slice mencantumkan kegiatan rutin yang ditunggangi dan *Ride Score* `>= 3`; skor `>= 4` dikerjakan lebih dulu sebagai *Minimum Viable Insight* sebelum konektor penuh. Urutan mengikuti tenggat (T-minus), bukan keindahan arsitektur.
5. **Jujur soal tenggat:** hanya kutip tenggat dari teks peraturan yang ada di repo; yang belum terverifikasi wajib ditandai (mis. Permendagri 17/2026).
6. **Kegiatan rutin baru ditemukan:** perbarui peta, `actor-registry.json`, CALM, dan roadmap (invarian §2.3).

---

## 8. Kalender Tenggat & Penjagaan Deterministik

1. **Kalender tenggat:** semua tenggat dan tanggal penting ada di [`kalender-tenggat.md`](docs/references/00-index/kalender-tenggat.md), dibangkitkan dari `kalender-tenggat.json` (`bun run calendar:build`). Jangan edit `.md` dengan tangan. Tenggat berpasal wajib punya kutipan verbatim yang dicek otomatis; `sumber-web-sekunder` dan `hipotesis` harus ditandai. Lihat tenggat mendekat: `bun run calendar:upcoming -- --today YYYY-MM-DD --days 45`.
2. **Tier guard:** hanya pemeriksaan offline dan bebas jam yang boleh menahan commit. Yang butuh jaringan atau tanggal berjalan terjadwal dan hanya melapor. Aturan dan daftar: [`04-penjagaan-deterministik.md`](docs/architecture/04-penjagaan-deterministik.md).
3. **Klaim hukum dan angka:** kutip dari teks arsip, jangan dari ingatan. Angka di dokumen dihitung ulang oleh guard (`fact-assertions.json`).
4. **Setelah mengubah skrip guard:** `bun run skills:sync` agar salinan `.claude` identik, lalu `bun run check:governance:test`.
5. **Slice kode:** `src/features/<slice>/` dengan `bun test`. Kunci API hanya dari environment lewat secret manager, tidak pernah ditulis ke berkas.

## 9. Titik Nyeri Pengguna & Invarian *Web-First* (`WF-01`)

Tujuh titik nyeri (pertanggungjawaban RPJMD, syarat desil, kecemasan rilis, sponsor-first, arah nilai, jawaban 12 jam, tekanan efisiensi & Coding Agent *Hub-and-Spoke*) dipetakan di [`05-peta-titik-nyeri-dan-arah-nilai.md`](docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md) (`EA-10`). Aturan: dosier `kerangka` belum jadi dasar jawaban, `T1` (12 jam) tanpa klaim sebab, desil hanya agregat di enklave, nama ditulis sebagai peran, dan Coding Agent dioperasikan BPS + Prakom/Statistisi Diskominfo. Arah & backcasting: [`06-arah-tujuan-dan-penarikan-mundur.md`](docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md). Prototipe deck: [`07-prototipe-deck-insight.md`](docs/architecture/07-prototipe-deck-insight.md). **Invarian `WF-01` (*Web-First Human Feedback*) & `UI-01` (*Modular <300L*):** setiap artefak butuh review manusia wajib tayang di portal web `laravel-rust` + Inertia + Svelte 5 (ramah HP/laptop, Mode Deck 1-klik, Timeline Jira SSoT, kartu konfirmasi `EA-02` -> PostgreSQL -> `sin feedback`), dan **setiap berkas sumber UI wajib `<= 300` baris** (`bun run check:ui-size`, terpasang di `.githooks/pre-commit` & `check:all`) sesuai [`DESIGN.md`](DESIGN.md) & [`.agents/skills/sin-editorial-publisher/SKILL.md`](.agents/skills/sin-editorial-publisher/SKILL.md). **Invarian `INV-PG-FIRST` (*PostgreSQL-First Analytics*):** sebelum membuat analisis/grafik web, cek dulu ketersediaan data di PostgreSQL; bila belum ada, tarik dari sumber resmi utama (API/publikasi) dan ingest ke PostgreSQL (`observations` + `raw_artifacts` + `source_watermarks`) terlebih dahulu; dilarang hardcode larik angka analisis di Svelte/static, dan seluruh handler analitis web/API wajib lewat loader `*_live` + `runtime.store()` (diaudit deterministik oleh `pg_first_audit.py`).
