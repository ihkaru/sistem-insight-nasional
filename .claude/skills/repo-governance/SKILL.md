---
name: repo-governance
description: >-
  Use when creating, editing, renaming, or reviewing repository governance files,
  roadmap phases (PH-xxxx), reference documents (docs/references/), README.md,
  GEMINI.md, AGENTS.md, or FINOS CALM architecture models to deterministically
  prevent documentation drift, broken links, roadmap inconsistencies, and path leaks.
---

# Repository Governance & Anti-Drift Skill

Skill ini menerapkan prinsip **Scripts over Prose** dan **Docs-as-Code** untuk menjaga agar seluruh dokumen, roadmap bernomor, registri referensi, `GEMINI.md`, `AGENTS.md`, `README.md`, dan model FINOS CALM tetap 100% sinkron dan deterministik.

---

## 1. Kapan Skill Ini Wajib Dijalankan

Aktifkan dan jalankan skrip verifikasi deterministik sebelum melakukan `commit` setiap kali ada perubahan pada:
1. `GEMINI.md`, `AGENTS.md`, atau `README.md`.
2. `docs/roadmap/README.md` atau `docs/roadmap/phases/*.md`.
3. `docs/references/**` (penambahan PDF, hasil ekstraksi, JSON kamus/audit, atau perubahan nama file).
4. `architecture/**` atau `docs/architecture/**`.

---

## 2. Alur Kerja Wajib (*Deterministic Exit Gate*)

Jalankan perintah berikut secara berurutan dari root repositori:

```bash
# 1. Jalankan unit test validator tata kelola
python3 -m unittest discover -s .agents/skills/repo-governance/scripts -p "test_*.py"

# 2. Jalankan pemeriksaan menyeluruh (CALM strict + drift/link/roadmap/portability)
bun run check:all
```

Jika hanya ingin memeriksa dokumen/roadmap dengan keluaran mesin (`--json`):

```bash
python3 .agents/skills/repo-governance/scripts/check_repo_drift.py --json
```

---

## 3. Aturan Baku Pencegahan *Drift*

1. **Thin Root Rules (`GEMINI.md` & `AGENTS.md` `< 100` baris):**
   - Pertahankan invarian keras (*CALM-First*, *entity_id*, *Zero Local Path Leak*, *Non-Bypass WAF*, *Bun-only*) di 25 baris teratas.
   - Jangan menimbun daftar file atau progres harian ke dalam `GEMINI.md`; cukup rujuk ke `docs/roadmap/`, `docs/references/00-index/`, dan skill ini.
2. **Roadmap Bernomor (`PH-0001` s.d. `PH-XXXX`):**
   - Setiap fase wajib memiliki ID unik `PH-\d{4}[A-Z]?` dan label eksekutor (`[AGENT`, `[HUMAN`, atau `[HYBRID`).
   - Dilarang menandai `[x]` (*DONE*) sebelum artefak keluarannya benar-benar ada di disk dan lolos cek tautan.
   - Setiap penambahan fase baru di atas gelombang terakhir wajib memperbarui tabel indeks di `docs/roadmap/README.md`.
3. **Referensi & Provenance (`docs/references/`):**
   - Setiap file `.json` wajib valid parser JSON.
   - Setiap PDF di folder `raw/` wajib memiliki berkas ekstraksi `.txt` atau kurasi `.md` non-kosong (`> 0` byte) dan tercatat di `docs/references/00-index/context-source-catalog.md`.
   - Saat mengganti nama atau memindahkan dokumen, wajib perbaiki seluruh tautan masuk lalu verifikasi dengan `check_repo_drift.py`.
4. **Sinkronisasi `README.md` & CALM:**
   - Pastikan struktur pohon folder dan navigasi cepat di `README.md` cocok dengan berkas nyata di disk.
   - Setiap node pemeran (`node-type: "actor"`) di model CALM wajib menyertakan `(entity_id)` kanonis pada `name` yang cocok dengan `docs/references/00-index/actor-registry.json` (diperiksa silang oleh `check_repo_drift.py`).
   - Setiap perubahan pada `architecture/**/*.architecture.json` wajib diikuti `bun run calm:validate` dan `bun run calm:docify` (atau `bun run calm:docify:svg` jika Chromium lokal tersedia).
5. **Pre-commit Hook Cepat (`.githooks/pre-commit`):**
   - Diaktifkan otomatis melalui `bun install` (`"prepare": "git config core.hooksPath .githooks"`).
   - Menjalankan cek kebocoran path/secret pada berkas *staged*, batas ukuran file tunggal `<= 25 MB`, validasi `.json` *staged*, `bun run check:governance` bila ada perubahan docs/roadmap/governance, serta `bun run calm:validate` bila ada perubahan di `architecture/`.
6. **Portabilitas & Keamanan:**
   - Nol path mesin lokal di luar repositori ini maupun URI `file://` pada berkas yang di-commit ke git (diperiksa deterministik oleh `scripts/lib/portability_and_calm.py`).
   - Nol kredensial mentah (`BPS_WEBAPI_KEY`, token GitHub/Infisical); injeksikan saat runtime via Infisical atau environment variable.

---

## 4. Checklist Wajib Saat Ada Konteks / Dokumen Baru

Setiap menerima konteks, regulasi, hasil wawancara pakar, atau dokumen baru, jalankan checklist ini sebelum selesai:

1. **Tempatkan di `docs/references/`** sesuai *governance tier*-nya; pastikan file tunggal `<= 25 MB` dan PDF di `raw/` punya ekstraksi `.txt`/`.md` non-kosong.
2. **Catat di `docs/references/00-index/context-source-catalog.md`** (sumber resmi, tanggal verifikasi, lokasi berkas).
3. **Mutakhirkan `actor-registry.json`** bila ada OPD/lembaga baru, pemekaran wilayah, atau perubahan nomenklatur (`status: "superseded"` + `replaced_by`, jangan hapus ID lama).
4. **Mutakhirkan `architecture/` (CALM-First)** bila alur/sistem/kontrol/pemeran bertambah (setiap node `actor` wajib memuat `(<entity_id>)`), lalu jalankan `bun run calm:validate` & `bun run calm:docify`.
5. **Mutakhirkan `docs/roadmap/` & `README.md`** bila ada fase `PH-*` yang tuntas (`[x]`), ter-*unblock*, atau folder baru yang perlu masuk navigasi.
6. **Jalankan Exit Gate** (`bun run check:governance:test && bun run check:all`) dan sinkronkan `.agents/skills/` ↔ `.claude/skills/` jika file skill berubah.

---

## 4. Guard Tambahan (Tier & Perintah)

Klasifikasi lengkap ada di `docs/architecture/04-penjagaan-deterministik.md` dan `docs/architecture/guard-registry.json`. Aturan ringkas: hanya pemeriksaan offline dan bebas jam yang boleh menahan commit.

| Perintah | Kegunaan | Tier |
|---|---|---|
| `bun run check:governance` | Seluruh bagian drift: tautan, roadmap, referensi, portabilitas, CALM, kalender, angka turunan, bukti data, mirror skill, registri guard | pre-commit |
| `bun run calendar:build` | Bangkitkan `kalender-tenggat.md` dari `kalender-tenggat.json` setelah mengubah JSON | pembangkit |
| `bun run guards:docs` | Bangkitkan tabel guard di dokumen kebijakan setelah mengubah registri | pembangkit |
| `bun run skills:sync` | Salin `.agents/skills` ke `.claude/skills` setelah mengubah skrip guard | perbaikan |
| `bun run check:diagrams` | Pastikan semua diagram SVG ter-render dan dokumen turunan sesuai model (butuh browser) | ci |
| `bun run calendar:upcoming -- --today YYYY-MM-DD` | Tenggat mendekat dan bukti tidak resmi yang menua (bergantung tanggal) | scheduled |
| `bun run watch:external` | Kontrak API SP2KP dan daftar pantau regulasi BPK (butuh jaringan) | scheduled |

Aturan menambah klaim: tenggat atau angka hukum baru wajib masuk `kalender-tenggat.json` atau `het-hap-acuan.json` dengan `evidence.snippet` yang dikutip verbatim dari teks arsip. Jangan menulis angka dari ingatan.
