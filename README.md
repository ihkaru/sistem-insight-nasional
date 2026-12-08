# Sistem Insight Nasional

**Tujuan besar repositori ini adalah membantu pemerintah daerah menghadirkan kesejahteraan yang benar-benar dirasakan masyarakat di tingkat mikro.**

Angka makro (seperti tingkat kemiskinan, pengangguran, pertumbuhan ekonomi, IPM, atau stunting) dan skor evaluasi tata kelola data (seperti EPSS dan TPSS) **bukan tujuan akhir**. Keduanya hanyalah **cermin dan efek samping** dari seberapa tepat program dan anggaran pemerintah dieksekusi di lapangan.

Repositori ini menyatukan data resmi BPS, data sektoral 23 dinas (OPD), pengetahuan pakar lapangan, dan bantuan AI (*Coding Agent*) agar:
1. **Program dan anggaran terbatas mendarat di sasaran yang tepat** (desa, pelaku usaha, dan keluarga yang paling membutuhkan) di tengah tekanan efisiensi anggaran.
2. **Pimpinan daerah dan BPS bisa menjawab pertanyaan strategis dengan cepat, jujur, dan berbasis bukti**, tanpa menambah aplikasi, formulir, atau rapat baru bagi OPD.
3. **Kualitas data dinas membaik dari hulu secara alami** begitu manfaat datanya terasa langsung—yang sebagai bonusnya ikut mengangkat nilai evaluasi statistik daerah.

**Studi Kasus Awal:** **Kabupaten Mempawah** (kode Kemendagri `61.02` / BPS `6104`), Provinsi Kalimantan Barat, dipimpin oleh Arsitek Sistem & Koordinator Pembinaan Statistik Sektoral BPS Kabupaten Mempawah. Setelah nilai final **EPSS 2026** keluar di angka `2,90` (peringkat 8 se-Kalbar, turun dari peringkat 1 dengan nilai `2,79` pada EPSS 2024; catatan praktisi), fokus saat ini adalah menguji presentasi 1-klik bagi pimpinan/narasumber lalu membenahi bukti dukung **2026–2027** pada lokus prioritas (**BPKAD** & **DPMPTSP-UKM**) menuju **EPSS 2028** (target $\ge 3,970$).

---

## Mulai dari Sini: Pahami Repositori Ini dalam 15 Menit

**Jangan membaca semua dokumen sekaligus.** Dokumen di repositori ini disusun dari yang paling mudah dipahami ke yang paling teknis. Ikuti 4 langkah di bawah ini secara berurutan agar Anda langsung menangkap gambaran utuh tanpa perlu menerjemahkan istilah teknis di awal.

### 1. Urutan Baca Utama (Cukup 4 Langkah)

| Langkah | Waktu | Baca Dokumen Ini | Apa yang Akan Anda Pahami |
|---|---:|---|---|
| **Langkah 1: Masalah & Arah** | 5 mnt | [Masalah nyata di lapangan](docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md) → [Arah tujuan & langkah mundur ke hari ini](docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md) | Tujuh persoalan sehari-hari pimpinan, BPS, dan OPD (jawaban mendesak `< 12 jam`, ketepatan sasaran bantuan, rasa ragu merilis data, hingga efisiensi anggaran), arah menuju 2028, dugaan yang masih perlu diuji, dan rencana 30 hari pertama. |
| **Langkah 2: Contoh Hasil & Daftar Kerja** | 5 mnt | [Tampilan Artikel & Paparan Terpadu](crates/sin-server/resources/js/pages/Article.svelte) (panduan: [arsitektur paparan](docs/architecture/07-prototipe-deck-insight.md)) → [Peta jalan kerja](docs/roadmap/README.md) & [kalender tenggat](docs/references/00-index/kalender-tenggat.md) | Bentuk nyata hasil olahan data publik untuk narasumber BPS dalam satu UI Artikel ↔ Paparan tanpa duplikasi HTML, urutan kerja yang memisahkan tugas **khusus manusia**, **khusus AI**, dan **bersama** ([versi terstruktur `roadmap.json`](docs/roadmap/roadmap.json)), serta tenggat resmi pemerintah daerah. |
| **Langkah 3: Peta Sistem dari Atas ke Bawah** | 5 mnt | [Peta besar sistem tujuan (10 kotak)](docs/architecture/09-to-be-layered-visual-diagrams.md) → [Cara menjaga arsitektur tetap ringan](docs/architecture/08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md) → [Catatan alasan keputusan penting](docs/architecture/adr/README.md) | Gambaran utuh sistem masa depan yang cukup dipahami dalam **2 menit** (lalu bisa diperdalam ke 4 bagian utama sesuai kebutuhan) beserta catatan 1 halaman tentang *mengapa* pilihan desain itu diambil. |
| **Langkah 4: Aturan Main** *(baca bila akan mengubah isi repo)* | 5 mnt | [10 prinsip kerja sistem](docs/architecture/01-enterprise-architecture-principles.md) → [19 risiko & pencegahannya](docs/architecture/02-high-level-risks-and-mitigations.md) → [Pemeriksa otomatis sebelum simpan](docs/architecture/04-penjagaan-deterministik.md) | Aturan privasi, kejujuran statistik, pencegahan halusinasi AI, serta pemeriksaan otomatis agar dokumen dan angka tidak saling bertentangan. |

### 2. Pilih Jalur Pintas Sesuai Peran Anda

- **Pimpinan BPS / Narasumber / Pimpinan Daerah** *(ingin melihat langsung manfaatnya)*:
  Buka [halaman Artikel & Mode Paparan Terpadu](crates/sin-server/resources/js/pages/Article.svelte) (rute live `/insight/ringkasan-eksekutif-pimpinan?mode=paparan`) → baca ringkasan [panduan ujinya](docs/architecture/07-prototipe-deck-insight.md) → catat tanggapan di [catatan reaksi pimpinan](docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md). *Anda tidak perlu membuka berkas kode atau JSON apa pun.*
- **Koordinator Pembinaan / Arsitek Sistem** *(ingin menentukan prioritas pekan ini)*:
  Baca [arah tujuan & langkah mundur](docs/architecture/06-arah-tujuan-dan-penarikan-mundur.md) → lihat [peta besar 10 kotak](docs/architecture/09-to-be-layered-visual-diagrams.md) → cek tugas khusus manusia yang siap jalan di [`roadmap.json`](docs/roadmap/roadmap.json).
- **Pranata Komputer (Prakom) & Statistisi Diskominfo** *(mitra penggerak teknis untuk 23 OPD)*:
  Baca bagian efisiensi & pembagian kerja di [peta masalah lapangan](docs/architecture/05-peta-titik-nyeri-dan-arah-nilai.md) → lihat rincian dapur kerja bersama di [peta sistem tujuan](docs/architecture/09-to-be-layered-visual-diagrams.md) → ikuti aturan teknis di [`GEMINI.md`](GEMINI.md).
- **AI Coding Agent** *(siap mengeksekusi pekerjaan teknis)*:
  Baca [`AGENTS.md`](AGENTS.md) → [`GEMINI.md`](GEMINI.md) → folder `.agents/skills/` → ambil tugas khusus agen yang siap jalan dari [`roadmap.json`](docs/roadmap/roadmap.json).

### 3. Kamus Mini (Agar Tidak Bingung Saat Membaca Dokumen Berikutnya)

| Istilah di Repo | Arti Singkat dalam Bahasa Sehari-hari |
|---|---|
| **EPSS & IPS** | *Evaluasi Penyelenggaraan Statistik Sektoral* & *Indeks Pembangunan Statistik* — penilaian resmi BPS atas mutu tata kelola data pemerintah daerah (siklus 2024 → 2026 → 2028). |
| **Dosier Indikator** | Lembar contekan siap pakai untuk tiap indikator RPJMD (cara hitung, jadwal rilis, batas ketidakpastian survei, dan jawaban baku) agar BPS siap menjawab pimpinan `< 12 jam`. |
| **Enklave Mikro** | Ruang pengolahan internal BPS yang terisolasi dan dilindungi hukum (UU Statistik & UU PDP) agar data individu/usaha (`SE2026`, `DTSEN`) tidak pernah bocor; yang keluar hanya ringkasan per desa/klaster. |
| **Sekali Dayung** | Aturan agar setiap keluaran menempel pada rapat/kegiatan yang sudah wajib dan terjadwal (rapat inflasi TPID, Renja/Musrenbang, LKPJ, Forum SDI), tanpa menambah rapat atau aplikasi baru. |
| **Pola *Hub-and-Spoke*** | Cara kerja hemat biaya: **BPS + Prakom/Statistisi Diskominfo** (*Hub*) mengoperasikan AI (*Coding Agent*), sedangkan **23 OPD** (*Spoke*) cukup menerima hasil jadi yang meringankan kerja mereka. |
| **CALM** | Standar terbuka (*FINOS Common Architecture Language Model*) untuk menuliskan peta sistem sebagai berkas terstruktur agar bisa dicek otomatis dan tidak cepat usang seperti gambar statis. |
| **ADR** | *Architecture Decision Record* — catatan 1 halaman berisi alasan di balik sebuah keputusan desain penting agar penerus tidak bertanya-tanya di masa depan. |
| **Guard** | Skrip pemeriksa otomatis yang mengecek tautan, angka, kutipan peraturan, dan keamanan rahasia sebelum perubahan disimpan ke Git. |

---

## Cara Kerja Sistem: Dari Realitas Mikro ke Angka Makro

Agar kesejahteraan benar-benar dirasakan warga dan terpantau jujur di angka makro, sistem ini menggabungkan data terbuka dengan ringkasan spasial aman privasi melalui 4 lapisan:

```mermaid
flowchart LR
    M["Lapisan Makro & Sektoral<br/>26 Target RPJMD, WebAPI BPS,<br/>23 OPD Bank Oneda (426 Dataset), APBD DJPK"]
    W["Peta Wilayah Wilkerstat 2026_1<br/>1.333 SLS/Sub-SLS · 67 Desa · 9 Kec<br/>90.915 Bangunan · 40.363 Usaha"]
    Z1["Enklave Mikro Internal BPS (UU Statistik & UU PDP)<br/>SE2026 (jenis usaha, izin NIB, halal/BPOM, tenaga kerja)<br/>& DTSEN (profil rumah tangga/kerentanan)"]
    G["Pemeriksa Otomatis & Konteks Pakar<br/>Peta CALM + Proteksi Privasi + Uji Galat Sampel (RSE)"]
    I["Intervensi Tepat Sasaran Lintas OPD<br/>BPKAD · DPMPTSPKUKM · Dinkes-PPKB · Disperindagnaker · Dinsos"]
    F["Dampak Kesejahteraan & Efek Samping Terukur<br/>Angka Makro Membaik · Skor EPSS & TPSS Naik Alami"]

    M --> G
    W --> G
    Z1 -->|"Hanya Ringkasan per Desa/Klaster (Tanpa Nama/Alamat)"| G
    G --> I --> F --> M
```

1. **Menghubungkan Indikator Makro dengan Sasaran Mikro (`SE2026` & `DTSEN`):**
   - **Data Makro & Sektoral** menunjukkan di mana target RPJMD Mempawah 2025–2029 perlu perhatian (misalnya kualitas lapangan kerja/pengangguran, stunting, investasi, dan realisasi anggaran).
   - **Data Mikro** memadukan hasil Sensus Ekonomi 2026 (`SE2026`: jenis usaha/KBLI, izin NIB, sertifikasi halal/BPOM, tenaga kerja) dan Data Tunggal Sosial Ekonomi (`DTSEN`, Inpres 4/2025) di atas peta wilayah resmi `Wilkerstat 2026_1` (`1.333` SLS, `67` desa, `9` kecamatan) agar program OPD tepat mendarat ke desa dan klaster usaha prioritas.
2. **Privasi Tanpa Kompromi:**
   - Pengolahan data individu/usaha berjalan **ketat di internal BPS** (tunduk pada UU No. 16/1997 tentang Statistik dan UU No. 27/2022 tentang Pelindungan Data Pribadi).
   - Yang mengalir ke repositori, AI eksternal, dan OPD hanyalah **ringkasan per wilayah/klaster tanpa nama dan alamat (bebas BNBA)** yang lolos ambang pengamanan sel kecil serta pengecekan batas galat survei (`RSE` — *Relative Standard Error*) dan konteks pakar.
3. **Pembuktian dari Hilir ke Hulu (*Low-Cost, High-Impact*):**
   - Tidak memaksa OPD membenahi data dulu sebelum melihat gunanya: mulai dari prototipe presentasi 1-klik bagi Kepala BPS/narasumber dan 2 lokus prioritas (**BPKAD** untuk belanja daerah & **DPMPTSP-UKM** untuk perizinan/UMKM). Begitu manfaatnya terasa, dorongan membenahi data hulu berjalan alami—dan sekaligus memenuhi indikator kritis EPSS (seperti keterbandingan data `20501`, konsistensi `20502`, analisis data `30302`, dan ketepatan waktu rilis `20302`).
4. **Sekali Dayung, Dua-Tiga Pulau Terlampaui:**
   - Setiap keluaran menempel pada kegiatan wajib yang sudah berjadwal (rapat inflasi TPID mingguan, Renja/Musrenbang/RKPD, LPPD/LKPJ, pembinaan statistik sektoral, Forum SDI). Peta jadwal dan dasar hukumnya ada di [`peta-kegiatan-rutin-tunggangan.md`](docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md) dan [`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](docs/references/01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md).

Rincian aset & skema mikro: [`aset-mikro-se2026-dan-dtsen-mempawah.md`](docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/aset-mikro-se2026-dan-dtsen-mempawah.md) | [`skema-mikro-se2026-dan-dtsen.md`](docs/references/05-standar-teknis-interoperabilitas/skema-mikro-se2026-dan-dtsen.md).

---

## Fondasi Arsitektur (*CALM-First*)

Agar AI maupun pengembang tidak membangun fitur serampangan yang melanggar aturan pemerintah atau membebani OPD, seluruh rancangan sistem dipetakan dan divalidasi lebih dulu melalui 4 fondasi berikut:

1. **10 Prinsip Kerja Arsitektur (`EA-01` s.d. `EA-10` — aturan privasi, standar data, sekali dayung, dan siap ditanya):** [`docs/architecture/01-enterprise-architecture-principles.md`](docs/architecture/01-enterprise-architecture-principles.md).
2. **19 Daftar Risiko & Pencegahannya (`RISK-01` s.d. `RISK-19` — dari kelelahan multi-portal OPD, privasi data, halusinasi AI, hingga tekanan efisiensi anggaran & literasi Coding Agent):** [`docs/architecture/02-high-level-risks-and-mitigations.md`](docs/architecture/02-high-level-risks-and-mitigations.md).
3. **Peta Kondisi Berjalan Lengkap (As-Is, FINOS CALM v1.3):** [`architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json`](architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json) — memodelkan 25 pemeran (lembaga pusat, provinsi, Bupati, DPRD, Inspektorat, BPS, Diskominfo, Bapperida, 23 OPD, kecamatan, 67 desa/kelurahan), 36 sistem/aset data (WebAPI BPS, INDAH, ROMANTIK, SPESIAL, SIMBATIK EPSS, DTSEN, SIPD e-Walidata, Bank Oneda, DJPK, SP2KP, SE2026, Wilkerstat `2026_1`, dan 4 slice alat bantu), 8 alur proses bisnis, dan 6 kontrol kepatuhan.
4. **Peta Visual Kondisi Berjalan & Sistem Tujuan Bertingkat:**
   - Kondisi berjalan (As-Is): [`docs/architecture/03-as-is-visual-diagrams.md`](docs/architecture/03-as-is-visual-diagrams.md) dan situs dokumentasi otomatis [`docs/architecture/as-is-generated/docs/index.md`](docs/architecture/as-is-generated/docs/index.md).
   - Sistem tujuan (To-Be, dirancang bertingkat agar mudah dipahami): [`docs/architecture/09-to-be-layered-visual-diagrams.md`](docs/architecture/09-to-be-layered-visual-diagrams.md) — **1 peta besar (10 kotak)** yang bisa diperdalam ke **4 bagian utama** (`architecture/to-be/subsystems/`) beserta linimasa evolusinya (`architecture/timelines/`), siap ditinjau arsitek pada gerbang pengesahan awal (`SG-01` & tinjauan hukum `PH-0023`).

---

## Struktur Repositori

```text
sistem-insight-nasional/
├── AGENTS.md                          # Ringkasan aturan lintas agen AI (merujuk GEMINI.md)
├── GEMINI.md                          # Aturan & pagar pengaman utama bagi AI Coding Agent
├── README.md                          # Halaman pengantar, urutan baca cepat, & peta navigasi
├── package.json                       # Skrip validasi arsitektur, pembangkit deck/dosier, & uji otomatis
├── Cargo.toml                         # Workspace Rust 3-crate (`sin-core`, `sin-cli`, `sin-server`)
├── Dockerfile                         # Build multi-tahap untuk `sin-server` & CLI `sin` (siap Coolify)
├── docker-compose.coolify.yml         # Stack produksi ThinkStation: PostgreSQL 16 + API + Worker + Scheduler
├── .env.example                       # Templat konfigurasi lingkungan PostgreSQL 16 (lokal & Coolify)
├── .github/workflows/governance.yml   # Pemeriksa otomatis di GitHub (CALM, unit test, tautan & angka)
├── .githooks/pre-commit               # Pemeriksa lokal cepat (<2 detik) sebelum commit
├── .agents/skills/                    # Keterampilan khusus agen: `calm`, `repo-governance`, `sin-cli`, `data-ingestor`
├── .claude/skills/                    # Salinan identik keterampilan agen untuk Claude Code
├── crates/                            # Mesin data Rust: DB sentral SDMX+/GSBPM (`sin-core`), CLI (`sin-cli`), & Backend/Worker/Scheduler `laravel-rust` (`sin-server`)
├── src/features/                      # Alat bantu Bun/TypeScript: lembar TPID, katalog BPS, dosier, deck presentasi
├── src/shared/                        # Pustaka bersama lintas fitur (pembaca target RPJMD, HTTP dengan jeda)
├── prototype/                         # Hasil jadi presentasi web 1-klik (dibangkitkan otomatis dari data)
├── architecture/
│   ├── as-is/                         # Peta CALM kondisi berjalan saat ini (inventaris lengkap)
│   ├── to-be/                         # Peta CALM sistem tujuan bertingkat (peta besar 10 kotak + 4 bagian rinci)
│   ├── timelines/                     # Linimasa perpindahan dari kondisi berjalan ke sistem tujuan + tautan ADR
│   ├── standards/                     # Skema kepatuhan Satu Data & privasi
│   └── url-mapping.json               # Pemetaan tautan lokal agar validasi berjalan 100% offline
└── docs/
    ├── architecture/                  # Urutan dokumen 01..09, folder `adr/`, & 136 diagram SVG hasil `calm docify`
    ├── references/                    # Sumber kebenaran konteks: regulasi PDF+ekstrak, audit portal, data wilayah, catatan pakar
    └── roadmap/                       # Peta jalan kerja (`README.md`, `roadmap.json` terstruktur, & berkas fase)
```

---

## Referensi Cepat & Perintah Utama

- **Katalog Sumber & Daftar Pemeran Resmi:** [`context-source-catalog.md`](docs/references/00-index/context-source-catalog.md) | [`actor-registry.json`](docs/references/00-index/actor-registry.json)
- **Audit Lapangan Mempawah:** [`daftar-opd-terdaftar.md`](docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/daftar-opd-terdaftar.md) | [`audit-dssd-sipd-ewalidata-6102.md`](docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/audit-dssd-sipd-ewalidata-6102.md) | [`2026-epss-mempawah-baseline-dan-strategi-2028.md`](docs/references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md)
- **Dosier Indikator & Respons Cepat 12 Jam:** [`dosier-indikator`](docs/references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/README.md) | [`protokol-12-jam.md`](docs/references/03-kabupaten-kota/61.02-mempawah/respons-cepat/protokol-12-jam.md) | [`contoh-lembar-bahan-tpid-2026-12-04.md`](docs/references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/contoh-lembar-bahan-tpid-2026-12-04.md)
- **Peta Ekosistem Platform & Regulasi:** [`ekosistem-platform-sdi-nasional.md`](docs/references/05-standar-teknis-interoperabilitas/ekosistem-platform-sdi-nasional.md) | [`kerangka-hukum-ssn-sdi.md`](docs/references/01-nasional/regulasi/kerangka-hukum-ssn-sdi.md) | [`pelajaran-akademisi-dan-komunitas.md`](docs/references/01-nasional/praktik-baik/pelajaran-akademisi-dan-komunitas.md)

```bash
# Pasang dependensi (memakai Bun)
bun install

# Cek peta arsitektur CALM (kondisi berjalan & seluruh peta tujuan bertingkat + linimasa)
bun run calm:validate
bun run calm:validate:all

# Cek konsistensi dokumen, tautan, angka turunan, & aturan repo (skill `repo-governance`)
bun run check:governance

# Pemeriksaan wajib sebelum commit (CALM + tata kelola repo)
bun run check:all

# Bangkitkan ulang situs dokumentasi dari peta CALM terbaru
bun run calm:docify

# Jalankan uji seluruh workspace Rust (DB sentral SDMX+/GSBPM, CLI `sin`, & backend `laravel-rust`)
cargo test --workspace

# Contoh CLI Agent-Ready: pisahkan to-do khusus manusia vs AI, ingest snapshot, lacak mutu, & audit Agent-Readiness
cargo run -p sin-cli -- todo --executor human --ready --json
cargo run -p sin-cli -- ingest snapshot --json
cargo run -p sin-cli -- quality --json
sin doctor --strict --json          # Audit deterministik 20-poin Agent-Readiness + Forensik Statistik (exit 0 jika 100% siap)
sin doctor --fix --strict --json    # Perbaikan idempoten (geo, parser CKAN, dedup BPS, satuan, flag anomali hulu)
```
