# Sistem Insight Nasional

> **Formula Inti:** `SDMX & WebAPI BPS + Portal Satu Data (CKAN) + Ekspor SIPD e-Walidata + Konteks Pakar Lapangan + Guardrails FINOS CALM + Coding Agent -> Insight Actionable Terpercaya + Kenaikan Maturitas Proses Bisnis Statistik (GSBPM / EPSS / TPSS)`

Repositori arsitektur dan rekayasa bagi **Sistem Insight Nasional** — platform berbasis AI Coding Agent yang memanfaatkan **Sistem Statistik Nasional (SSN)** dan ekosistem **Satu Data Indonesia (SDI)** lintas tingkatan (**Nasional -> Provinsi -> Kabupaten/Kota -> Kecamatan -> OPD/Dinas -> Desa/Kelurahan**) untuk menghasilkan insight pembangunan yang *actionable*, patuh hukum, bebas halusinasi statistik, dan terukur.

**Studi Kasus Awal:** **Kabupaten Mempawah** (`Kemendagri: 61.02` | `BPS: 6104`), Provinsi Kalimantan Barat (`61` / `6100`), dipimpin oleh Arsitek Sistem dari BPS Kabupaten Mempawah (menyongsong peran Koordinator Pembinaan Statistik Sektoral 2027 dan target EPSS 2028 IPS $\ge 3,970$).

---

## Mengapa Repositori Ini Dibangun Dengan Pendekatan *CALM-First*?

Sebelum menulis kode konektor maupun agen analitik, repositori ini memetakan **tiga fondasi arsitektur utama** terlebih dahulu:
1. **Prinsip Arsitektur Enterprise (`EA-01` s.d. `EA-08`):** [`docs/architecture/01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md) — selaras dengan TOGAF ADM, UN Fundamental Principles of Official Statistics, SPBE, UU SDI, UU PDP, dan Perbup Mempawah.
2. **Register Risiko Tingkat Tinggi & Mitigasi (`RISK-01` s.d. `RISK-12`):** [`docs/architecture/02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md) — mitigasi kelelahan multi-portal OPD (Bank Oneda vs SIPD e-Walidata vs INDAH/ROMANTIK/SPESIAL), perubahan UU SDI & RUU Statistik, pelindungan data pribadi (UU PDP / DTSEN), halusinasi AI (RSE/DEFF), hingga adopsi kebijakan.
3. **Model Arsitektur As-Is Lengkap (FINOS CALM v1.3):** [`architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json`](architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json) — memodelkan 14 pemeran (termasuk BIG, Kemenkeu, Kemendagri, Kemendes, Kecamatan Walidata Pendukung, 23 OPD, 67 Desa/Kelurahan), 14 sistem/platform (WebAPI BPS, INDAH, ROMANTIK v3, SPESIAL, SIMBATIK EPSS, DTSEN, SIPD-RI e-Walidata, Prodeskel/SDGs Desa, JIGN, SIKD, `data.go.id`, `data.kalbarprov.go.id`, Bank Oneda CKAN, JDIH), 3 alur proses bisnis, dan 3 kontrol kepatuhan.
4. **Visualisasi Arsitektur As-Is (GitHub Mermaid & CALM Docify):** [`docs/architecture/03-as-is-visual-diagrams.md`](docs/architecture/03-as-is-visual-diagrams.md) (dapat langsung dirender di GitHub) serta keluaran Docusaurus otomatis [`docs/architecture/as-is-generated/docs/index.md`](docs/architecture/as-is-generated/docs/index.md).

*(Model **To-Be** dalam FINOS CALM baru akan dirancang setelah seluruh pemetaan konteks As-Is dan horizon regulasi masa depan diverifikasi tuntas).*

---

## Struktur Repositori

```text
sistem-insight-nasional/
├── AGENTS.md                          # Jembatan aturan ringkas lintas agen (merujuk GEMINI.md)
├── GEMINI.md                          # Aturan & guardrails portabel untuk AI Coding Agent
├── README.md                          # Ringkasan repositori, arsitektur, & panduan cepat
├── package.json                       # Skrip @finos/calm-cli & check:governance / check:all
├── .github/workflows/governance.yml   # CI gate otomatis (CALM, unit test, link/drift/portability)
├── .githooks/pre-commit               # Pre-commit cepat (<2s) anti-leak secret/path, size cap, JSON & CALM gate
├── .agents/skills/
│   ├── calm/                          # Skill & 14 prompt resmi hasil `calm init-ai -p codex`
│   └── repo-governance/               # Skill & validator deterministik anti-drift docs/roadmap
├── .claude/skills/
│   ├── calm/                          # Skill & 14 prompt resmi hasil `calm init-ai -p claude`
│   └── repo-governance/               # Salinan sinkron skill tata kelola repo
├── architecture/
│   ├── as-is/                         # Model FINOS CALM kondisi berjalan (As-Is lengkap)
│   ├── standards/                     # Skema standar & kontrol kepatuhan CALM
│   └── url-mapping.json               # Pemetaan URL lokal untuk validasi offline deterministik
└── docs/
    ├── architecture/
    │   ├── 01-enterprise-architecture-principles.md
    │   ├── 02-high-level-risks-and-mitigations.md
    │   ├── 03-as-is-visual-diagrams.md # Visualisasi Mermaid As-Is render langsung di GitHub
    │   └── as-is-generated/           # Dokumentasi & 58 SVG hasil `calm docify`
    ├── references/                    # Single Source of Truth (SSOT) konteks lintas level
    │   ├── 00-index/                  # actor-registry.json & context-source-catalog.md
    │   ├── 01-nasional/               # Regulasi PDF + ekstrak, lembaga pusat, materi PSS & Romantik v3
    │   ├── 02-provinsi/               # Konteks Provinsi (studi kasus: 61-kalimantan-barat)
    │   ├── 03-kabupaten-kota/         # Konteks Kab/Kot (61.02-mempawah: Perbup, RPJMD/RPJPD, 23 OPD, pakar)
    │   ├── 04-desa-kelurahan/         # Konteks 9 Kec / 7 Kel / 60 Desa, crosswalk 10-digit & Desa Cantik
    │   └── 05-standar-teknis-interoperabilitas/ # SDMX, SDSN JSON, WebAPI BPS, CKAN, RSE, GSBPM-EPSS
    └── roadmap/                       # Peta jalan dua-kecepatan PH-0001..PH-0120+ ([AGENT] vs [HUMAN] vs [HYBRID])
```

---

## Navigasi Cepat Dokumen Kunci

- **Instruksi Agen & Exit Gates:** [`GEMINI.md`](GEMINI.md)
- **Prinsip EA & Risiko:** [`01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md) | [`02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md)
- **Visualisasi Arsitektur As-Is:** [`03-as-is-visual-diagrams.md`](docs/architecture/03-as-is-visual-diagrams.md) | [`as-is-generated/docs/index.md`](docs/architecture/as-is-generated/docs/index.md)
- **Katalog Referensi & Registri Pemeran:** [`context-source-catalog.md`](docs/references/00-index/context-source-catalog.md) | [`actor-registry.json`](docs/references/00-index/actor-registry.json)
- **Peta Ekosistem Platform & Hukum:** [`ekosistem-platform-sdi-nasional.md`](docs/references/05-standar-teknis-interoperabilitas/ekosistem-platform-sdi-nasional.md) | [`kerangka-hukum-ssn-sdi.md`](docs/references/01-nasional/regulasi/kerangka-hukum-ssn-sdi.md)
- **Audit Lapangan Mempawah:** [`daftar-opd-terdaftar.md`](docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/daftar-opd-terdaftar.md) | [`2026-epss-mempawah-baseline-dan-strategi-2028.md`](docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md)
- **Peta Jalan Implementasi Bernomor:** [`docs/roadmap/README.md`](docs/roadmap/README.md)

---

## Perintah Validasi & Dokumentasi (`@finos/calm-cli`)

```bash
# Install dependencies (menggunakan Bun)
bun install

# Exit gate wajib: validasi ketat model arsitektur FINOS CALM (harus 0 error & 0 warning)
bun run calm:validate

# Audit anti-drift deterministik (link Markdown, roadmap PH-*, JSON referensi, portabilitas)
bun run check:governance

# Jalankan seluruh gate tata kelola sekaligus (CALM + anti-drift) sebelum commit
bun run check:all

# Hasilkan ulang situs dokumentasi & diagram dari model CALM terbaru
bun run calm:docify
```
