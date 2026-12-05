# Sistem Insight Nasional

> **Formula Inti:** `SDMX & WebAPI BPS + Portal Satu Data (CKAN) + Ekspor SIPD e-Walidata + Konteks Pakar Lapangan + Guardrails FINOS CALM + Coding Agent -> Insight Actionable Terpercaya + Kenaikan Maturitas Proses Bisnis Statistik (GSBPM / EPSS / TPSS)`

Repositori arsitektur dan rekayasa bagi **Sistem Insight Nasional** — platform berbasis AI Coding Agent yang memanfaatkan **Sistem Statistik Nasional (SSN)** dan ekosistem **Satu Data Indonesia (SDI)** lintas tingkatan (**Nasional -> Provinsi -> Kabupaten/Kota -> Kecamatan -> OPD/Dinas -> Desa/Kelurahan**) untuk menghasilkan insight pembangunan yang *actionable*, patuh hukum, bebas halusinasi statistik, dan terukur.

**Studi Kasus Awal:** **Kabupaten Mempawah** (`Kemendagri: 61.02` | `BPS: 6104`), Provinsi Kalimantan Barat (`61` / `6100`), dipimpin oleh Arsitek Sistem dari BPS Kabupaten Mempawah (Koordinator Pembinaan Statistik Sektoral 23 OPD; pasca **EPSS 2024 `2,79` peringkat 1 → EPSS 2026 final `2,90` peringkat 8** `[praktisi]`, menuju target **EPSS 2028 IPS $\ge 3,970$** dengan bukti dukung **2026–2027**).

> **Penggerak Bersama:** Keinginan lintas OPD, Kepala Dinas, Bupati, dan Kepala BPS membawa Mempawah lebih sejahtera—**tidak hanya tergambar di angka makro, tetapi benar-benar dirasakan secara mikro**, dengan cara kerja ***low-cost, high-impact*** di tengah efisiensi anggaran.

---

## Mulai dari Sini: Urutan Baca Cepat (Anti-*Cognitive Debt*)

Terinspirasi dari struktur dokumentasi resmi FINOS CALM (*Introduction → Getting Started per Peran → Core Concepts bertingkat → Reference*), **jangan membaca semua dokumen sekaligus**. Ikuti urutan 4 langkah berikut agar gambaran utuh repo ini bisa dikuasai dalam **$\le 20$ menit** tanpa tenggelam di detail teknis:

### Urutan Baca Utama (Dari Gambaran Besar ke Detail)

| Tahap | Waktu | Baca Berkas Ini | Pertanyaan yang Terjawab |
|---|---:|---|---|
| **1. Mengapa & Masalah Nyata** | 5 mnt | [`05-peta-titik-nyeri-dan-arah-nilai.md`](docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md) → [`06-arah-tujuan-dan-penarikan-mundur.md`](docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md) | 7 titik nyeri lapangan (termasuk efisiensi & Coding Agent *Hub-and-Spoke*), pohon tujuan (`T0`–`T5`), penarikan mundur `M6 → M1`, dan asumsi uji `A1`–`A5`. |
| **2. Bukti Nyata & Rencana Kerja** | 5 mnt | [`07-prototipe-deck-insight.md`](docs/architecture/07-prototipe-deck-insight.md) (dan buka [`prototype/deck-indikator-strategis/index.html`](prototype/deck-indikator-strategis/index.html)) → [`docs/roadmap/README.md`](docs/roadmap/README.md) & [`roadmap.json`](docs/roadmap/roadmap.json) | Bagaimana rantai nilai *Hilir → Hulu* diuji lewat deck 1-klik, siapa mengerjakan apa (`human_only` / `agent_only` / `hybrid`), dan tenggat di [`kalender-tenggat.md`](docs/references/00-index/kalender-tenggat.md). |
| **3. Arsitektur Bertingkat (L1 → L2)** | 5 mnt | [`08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md`](docs/architecture/08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md) → [`09-to-be-layered-visual-diagrams.md`](docs/architecture/09-to-be-layered-visual-diagrams.md) → [`adr/README.md`](docs/architecture/adr/README.md) | Peta besar To-Be **L1 Context (`10` node, paham 2 menit)**, *zoom-in* ke 4 subsistem L2 (`detailed-architecture`), dan alasan keputusan besar (`ADR-0001`–`ADR-0003`). |
| **4. Guardrails & Referensi Dalam** | 5 mnt | [`01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md) → [`02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md) → [`04-penjagaan-deterministik.md`](docs/architecture/04-penjagaan-deterministik.md) | Aturan main `EA-01`–`EA-10`, mitigasi `RISK-01`–`RISK-19`, dan 21 guard otomatis. *(Buka [`03-as-is-visual-diagrams.md`](docs/architecture/03-as-is-visual-diagrams.md) & [`context-source-catalog.md`](docs/references/00-index/context-source-catalog.md) hanya saat butuh audit mendalam).* |

### Jalur Pintas Menurut Peran (*Persona Paths*)

- **Pimpinan BPS / Narasumber / Pemda:** Langsung buka [`prototype/deck-indikator-strategis/index.html`](prototype/deck-indikator-strategis/index.html) → baca [`07-prototipe-deck-insight.md`](docs/architecture/07-prototipe-deck-insight.md) → catat reaksi di [`peta-sponsor-menurut-peran.md`](docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md). *(Cukup ini, tidak perlu membaca JSON/kode).*
- **Arsitek Sistem / Koordinator Pembinaan:** Baca [`06-arah-tujuan-dan-penarikan-mundur.md`](docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md) → [`09-to-be-layered-visual-diagrams.md`](docs/architecture/09-to-be-layered-visual-diagrams.md) (L1) → [`adr/README.md`](docs/architecture/adr/README.md) → cek tugas `human_only` siap jalan di [`roadmap.json`](docs/roadmap/roadmap.json).
- **Prakom / Statistisi Diskominfo (*Co-Driver Hub*):** Baca [`05-peta-titik-nyeri-dan-arah-nilai.md`](docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md) (`P7`) → [`09-to-be-layered-visual-diagrams.md`](docs/architecture/09-to-be-layered-visual-diagrams.md) (`L2-03`) → [`GEMINI.md`](GEMINI.md) → coba `bun run deck:build` & `bun run check:all`.
- **AI Coding Agent (AGY CLI / Codex / Claude):** Baca [`AGENTS.md`](AGENTS.md) → [`GEMINI.md`](GEMINI.md) → `.agents/skills/` → ambil tugas `agent_only` siap jalan dari [`roadmap.json`](docs/roadmap/roadmap.json).

---

## Strategi Tingkat Tinggi (*High-Level Strategy*): Dari Indikator Makro ke Intervensi Mikro

Tujuan akhir repositori ini tidak berhenti pada dasbor deskriptif, melainkan membangun **mesin kebijakan daerah berbasis bukti** yang menghubungkan target pembangunan makro hingga sasaran intervensi mikro dan mendorong perbaikan proses bisnis statistik OPD secara terukur:

```mermaid
flowchart LR
    M["Lapisan Makro & Sektoral<br/>26 Target RPJMD, WebAPI BPS,<br/>23 OPD CKAN (426 Dataset), APBD DJPK"]
    W["Jembatan Spasial Wilkerstat 2026_1<br/>1.333 SLS/Sub-SLS · 67 Desa · 9 Kec<br/>90.915 Bangunan · 40.363 Usaha"]
    Z1["Enklave Mikrodata Internal BPS (NDA & UU PDP)<br/>SE2026 Level Kab. (se2026_nested: KBLI, NIB, Halal/BPOM, Omzet, TK)<br/>& DTSEN (nested_dtsen_var: Ijazah, Status Kerja, Hunian)"]
    G["Guardrails Ganda<br/>CALM To-Be + Disclosure Control + RSE/CI + Konteks Pakar"]
    I["Intervensi Mikro Terarah Lintas OPD<br/>BPKAD · DPMPTSPKUKM · Dinkes-PPKB · Disperindagnaker · Dinsos"]
    F["Flywheel Maturitas Statistik<br/>Kenaikan EPSS/IPS (20501/20502/30302/20302) & TPSS 99,09"]

    M --> G
    W --> G
    Z1 -->|"Agregasi Sub-SLS / Klaster Bebas BNBA"| G
    G --> I --> F --> M
```

1. **Resolusi Ganda: Makro Indikator ↔ Intervensi Mikro (`SE2026` & `DTSEN`):**
   - **Lapisan Makro & Sektoral** mendeteksi deviasi terhadap 26 target RPJMD Mempawah 2025–2029 (mis. *Tingkat Pengangguran Terbuka*, *Stunting*, *Realisasi Investasi*, *IPKD*).
   - **Arah Besar Intervensi Mikro** memadukan **data Sensus Ekonomi 2026 (`SE2026`)** level Kabupaten Mempawah yang dipegang BPS Mempawah (`KBLI`, kepatuhan `NIB`, sertifikasi halal/BPOM, digitalisasi, nilai tambah, tenaga kerja) dan **data `DTSEN`** (`Inpres 4/2025` untuk profil rumah tangga/individu, ijazah, status pekerjaan, kondisi hunian) melalui **kerangka spasial Wilkerstat `2026_1` (`1.333` SLS/Sub-SLS, `67` Desa, `9` Kec)** agar rekomendasi OPD tepat mendarat ke desa/SLS/klaster prioritas.
2. **Privasi Tanpa Kompromi (*Privacy-Preserving Zone*):**
   - Pengolahan mikrodata `SE2026` & `DTSEN` berjalan **ketat di Zona Internal BPS** yang terlindungi NDA FASIH-DATA, UU No. 16/1997, dan UU No. 27/2022 (UU PDP).
   - Output yang mengalir ke repositori, LLM eksternal, dan lintas OPD hanyalah **agregat spasial/klaster teranonimisasi bebas BNBA** yang lolos ambang sel kecil (*disclosure avoidance*) serta pemeriksaan **`RSE` & konteks pakar**.
3. **Eksekusi Dua-Kecepatan (`[AGENT]` Cepat vs `[HUMAN]` Panjang):**
   - Coding agent langsung menuntaskan infrastruktur deterministik (FINOS CALM, VSA `src/features/`, WebAPI BPS via Infisical, CKAN, DJPK, Wilkerstat `2026_1`, Golden Eval Suite) tanpa menganggur menunggu pembukaan akses DSSD SIPD, wawancara 23 OPD, maupun terbitnya PP UU SDI & RUU Statistik.
4. **Flywheel Pembuktian Nilai (`Insight -> Kepercayaan -> EPSS/TPSS`):**
   - Membuktikan kegunaan nyata data melalui 5 Pilot OPD — terutama **2 Lokus Emas 2028 (`BPKAD` & `DPMPTSPKUKM`)** serta sektor ketenagakerjaan (`TPT`) & kesehatan (`Stunting`) — sehingga setiap analisis otomatis memproduksi eviden bagi indikator lemah **EPSS (`20501`, `20502`, `30302`, `20302`)** dan mendorong perbaikan GSBPM di seluruh 23 OPD.

5. **Sekali Dayung, Dua-Tiga Pulau Terlampaui (Hibrida, Anggaran Serendah Mungkin):**
   - Setiap keluaran **menempel pada kegiatan rutin yang sudah wajib dan berjadwal** (rapat TPID mingguan, Renja/Musrenbang/RKPD, LPPD/LKPJ, pembinaan PSS/EPSS, Forum SDI), bukan portal, form, atau rapat baru. Coding agent menyiapkan draf, manusia hanya memvalidasi dan membawa ke rapat yang sudah terjadwal.
   - Penentu prioritas adalah *Ride Score* dan tenggat siklus: jendela terdekat adalah **Januari–Maret 2027**. Peta dan dasar hukumnya: [`peta-kegiatan-rutin-tunggangan.md`](docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md) dan [`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](docs/references/01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md).

Rincian aset & skema mikro: [`aset-mikro-se2026-dan-dtsen-mempawah.md`](docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/aset-mikro-se2026-dan-dtsen-mempawah.md) | [`skema-mikro-se2026-dan-dtsen.md`](docs/references/05-standar-teknis-interoperabilitas/skema-mikro-se2026-dan-dtsen.md).

---

## Mengapa Repositori Ini Dibangun Dengan Pendekatan *CALM-First*?

Sebelum menulis kode konektor maupun agen analitik, repositori ini memetakan **tiga fondasi arsitektur utama** terlebih dahulu:
1. **Prinsip Arsitektur Enterprise (`EA-01` s.d. `EA-10`):** [`docs/architecture/01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md) — selaras dengan TOGAF ADM, UN Fundamental Principles of Official Statistics, SPBE, UU SDI, UU PDP, dan Perbup Mempawah.
2. **Register Risiko Tingkat Tinggi & Mitigasi (`RISK-01` s.d. `RISK-19`):** [`docs/architecture/02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md) — mitigasi kelelahan multi-portal OPD (Bank Oneda vs SIPD e-Walidata vs INDAH/ROMANTIK/SPESIAL), perubahan UU SDI & RUU Statistik, pelindungan data pribadi (UU PDP / DTSEN), halusinasi AI (RSE/DEFF), tekanan efisiensi anggaran & literasi Coding Agent (*Hub-and-Spoke*), hingga adopsi kebijakan.
3. **Model Arsitektur As-Is Lengkap (FINOS CALM v1.3):** [`architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json`](architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json) — memodelkan 25 pemeran (termasuk BIG, Kemenkeu, Kemendagri, Kemendes, Kemendag, Bapanas, BI/TPID, Kecamatan Walidata Pendukung, Bupati, DPRD, Inspektorat, 23 OPD, 67 Desa/Kelurahan), 36 sistem/aset data (WebAPI BPS, INDAH, ROMANTIK v3, SPESIAL, SIMBATIK EPSS, DTSEN, SIPD-RI e-Walidata, Prodeskel/SDGs Desa, JIGN, SIKD, `data.go.id`, `data.kalbarprov.go.id`, Bank Oneda CKAN, JDIH, SP2KP, SISP, INATRADE-OSS, SIPD perencanaan, layanan TPID `harga-api`, SE2026 FASIH/IPAS, Wilkerstat `2026_1`), 8 alur proses bisnis, dan 6 kontrol kepatuhan.
4. **Visualisasi Arsitektur As-Is & To-Be Bertingkat (GitHub Mermaid & CALM Docify):** As-Is di [`docs/architecture/03-as-is-visual-diagrams.md`](docs/architecture/03-as-is-visual-diagrams.md) & [`docs/architecture/as-is-generated/docs/index.md`](docs/architecture/as-is-generated/docs/index.md); To-Be bertingkat **L1 Context (`10` node) + 4 subsistem L2 (`detailed-architecture`) + `timeline.json`** di [`docs/architecture/09-to-be-layered-visual-diagrams.md`](docs/architecture/09-to-be-layered-visual-diagrams.md) (menunggu pengesahan `SG-01`/`PH-0023`).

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
├── src/features/                      # Slice kode Bun/TypeScript: tpid-weekly-brief, bps-webapi-catalog, indicator-dossier, insight-deck
├── src/shared/                        # Kode bersama lintas slice (parser RPJMD, HTTP dengan backoff)
├── prototype/                         # Prototipe presentasi satu berkas (deck insight), dibangkitkan dari model
├── architecture/
│   ├── as-is/                         # Model FINOS CALM kondisi berjalan (As-Is lengkap)
│   ├── to-be/                         # Model FINOS CALM target bertingkat: L1 Context + subsystems/l2-01..04
│   ├── timelines/                     # Linimasa evolusi As-Is -> To-Be v1 tertaut ADR
│   ├── standards/                     # Skema standar & kontrol kepatuhan CALM
│   └── url-mapping.json               # Pemetaan URL lokal untuk validasi offline deterministik
└── docs/
    ├── architecture/
    │   ├── 01-enterprise-architecture-principles.md
    │   ├── 02-high-level-risks-and-mitigations.md
    │   ├── 03-as-is-visual-diagrams.md # Visualisasi Mermaid As-Is render langsung di GitHub
    │   ├── 04-penjagaan-deterministik.md # Guard mana yang menahan commit, mana yang terjadwal
    │   ├── 05-peta-titik-nyeri-dan-arah-nilai.md # Tujuh titik nyeri (termasuk efisiensi & Coding Agent Hub-and-Spoke)
    │   ├── 06-arah-tujuan-dan-penarikan-mundur.md # Penilaian arah, langkah mundur dari tujuan ke As-Is
    │   ├── 07-prototipe-deck-insight.md # Spesifikasi prototipe deck untuk menguji rantai sebab
    │   ├── 08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md # Strategi anti-cognitive debt & CALM L1->L2
    │   ├── 09-to-be-layered-visual-diagrams.md # Visualisasi bertingkat To-Be L1 Context & 4 Subsistem L2
    │   ├── adr/                       # Architecture Decision Records (ADR-0001..0003)
    │   └── as-is-generated/           # Dokumentasi & 136 diagram SVG hasil `calm docify`
    ├── references/                    # Single Source of Truth (SSOT) konteks lintas level
    │   ├── 00-index/                  # actor-registry.json & context-source-catalog.md
    │   ├── 01-nasional/               # Regulasi PDF + ekstrak, lembaga pusat, materi PSS & Romantik v3
    │   ├── 02-provinsi/               # Konteks Provinsi (studi kasus: 61-kalimantan-barat)
    │   ├── 03-kabupaten-kota/         # Konteks Kab/Kot (61.02-mempawah: Perbup, RPJMD/RPJPD, 23 OPD, aset SE2026/DTSEN, pakar, dosier indikator, respons cepat)
    │   ├── 04-desa-kelurahan/         # Konteks 9 Kec / 67 Desa, crosswalk 10-digit, Desa Cantik, & Wilkerstat 2026_1 (1.333 SLS)
    │   └── 05-standar-teknis-interoperabilitas/ # SDMX, SDSN JSON, Skema SE2026/DTSEN, WebAPI BPS, CKAN, RSE, GSBPM-EPSS
    └── roadmap/                       # Peta jalan dua-kecepatan PH-0001..PH-0120+ ([AGENT] vs [HUMAN] vs [HYBRID])
```

---

## Navigasi Cepat Dokumen Kunci

- **Instruksi Agen & Exit Gates:** [`GEMINI.md`](GEMINI.md)
- **Prinsip EA & Risiko:** [`01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md) | [`02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md)
- **Visualisasi Arsitektur As-Is & To-Be Bertingkat:** [`03-as-is-visual-diagrams.md`](docs/architecture/03-as-is-visual-diagrams.md) | [`08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md`](docs/architecture/08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md) | [`09-to-be-layered-visual-diagrams.md`](docs/architecture/09-to-be-layered-visual-diagrams.md) | [`adr/README.md`](docs/architecture/adr/README.md) | [`as-is-generated/docs/index.md`](docs/architecture/as-is-generated/docs/index.md)
- **Katalog Referensi & Registri Pemeran:** [`context-source-catalog.md`](docs/references/00-index/context-source-catalog.md) | [`actor-registry.json`](docs/references/00-index/actor-registry.json)
- **Strategi Intervensi Mikro (`SE2026`/`DTSEN` & `Wilkerstat 2026_1`):** [`aset-mikro-se2026-dan-dtsen-mempawah.md`](docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/aset-mikro-se2026-dan-dtsen-mempawah.md) | [`skema-mikro-se2026-dan-dtsen.md`](docs/references/05-standar-teknis-interoperabilitas/skema-mikro-se2026-dan-dtsen.md) | [`wilkerstat-2026`](docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/catatan-anomali-wilkerstat-6104.md)
- **Peta Ekosistem Platform & Hukum:** [`ekosistem-platform-sdi-nasional.md`](docs/references/05-standar-teknis-interoperabilitas/ekosistem-platform-sdi-nasional.md) | [`kerangka-hukum-ssn-sdi.md`](docs/references/01-nasional/regulasi/kerangka-hukum-ssn-sdi.md)
- **Audit Lapangan Mempawah:** [`daftar-opd-terdaftar.md`](docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/daftar-opd-terdaftar.md) | [`audit-dssd-sipd-ewalidata-6102.md`](docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/audit-dssd-sipd-ewalidata-6102.md) | [`2026-epss-mempawah-baseline-dan-strategi-2028.md`](docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md)
- **Titik Nyeri Pengguna & Arah Nilai:** [`05-peta-titik-nyeri-dan-arah-nilai.md`](docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md) | [`06-arah-tujuan-dan-penarikan-mundur.md`](docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md) | [`07-prototipe-deck-insight.md`](docs/architecture/07-prototipe-deck-insight.md) | [`peta-sponsor-menurut-peran.md`](docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md) | [`dosier-indikator`](docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/README.md) | [`protokol-12-jam.md`](docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/protokol-12-jam.md) | [`pelajaran-akademisi-dan-komunitas.md`](docs/references/01-nasional/praktik-baik/pelajaran-akademisi-dan-komunitas.md)
- **Kalender Tenggat & Penjagaan Deterministik:** [`kalender-tenggat.md`](docs/references/00-index/kalender-tenggat.md) | [`04-penjagaan-deterministik.md`](docs/architecture/04-penjagaan-deterministik.md) | [`contoh-lembar-bahan-tpid-2026-12-04.md`](docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/contoh-lembar-bahan-tpid-2026-12-04.md)
- **Peta Kegiatan Rutin & Tunggangan (*Sekali Dayung*):** [`peta-kegiatan-rutin-tunggangan.md`](docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md) | [`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](docs/references/01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md)
- **Peta Jalan Implementasi Bernomor:** [`docs/roadmap/README.md`](docs/roadmap/README.md) | [`docs/roadmap/roadmap.json`](docs/roadmap/roadmap.json)

---

## Perintah Validasi & Dokumentasi (`@finos/calm-cli`)

```bash
# Install dependencies (menggunakan Bun)
bun install

# Exit gate wajib: validasi ketat model arsitektur FINOS CALM (As-Is & seluruh L1/L2 To-Be + timeline)
bun run calm:validate
bun run calm:validate:all

# Audit anti-drift deterministik (link Markdown, roadmap PH-*, JSON referensi, portabilitas)
bun run check:governance

# Jalankan seluruh gate tata kelola sekaligus (CALM + anti-drift) sebelum commit
bun run check:all

# Hasilkan ulang situs dokumentasi & diagram dari model CALM terbaru
bun run calm:docify
```
