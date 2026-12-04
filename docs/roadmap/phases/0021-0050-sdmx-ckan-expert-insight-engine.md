# Fase `PH-0021` – `PH-0050`: Arsitektur To-Be (CALM), Guardrail, Konektor Data, & Pilot Insight Engine

**Rentang Waktu Estimasi:** Bulan 2–5 (`2027 Q1 – Q2`)  
Prasyarat desain final: `SG-01` (`PH-0020`). Namun seluruh blok bertanda **`[AGENT - Cepat]`** pada kode/kontrak independen dapat mulai dibangun paralel tanpa harus menunggu berkas manual yang masih tertunda.

---

## Wave 2: Spesifikasi Arsitektur To-Be, Kontrak Ukur, & CI Gate

- [ ] **`PH-0021` `[AGENT - Cepat]`** **CALM Patterns & Guardrail Controls (`architecture/patterns/`):** Definisikan pola arsitektur baku perusahaan (*Context-Paired Ingestion Pattern*, *Privacy & UU PDP Disclosure Control*, *Cross-Level Registry Adapter* berdasar `entity_id`, serta *Human-in-the-Loop Sign-off*).
- [ ] **`PH-0022` `[AGENT - Cepat]`** **Model Arsitektur Target To-Be (`architecture/to-be/`):** Susun `architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json` beserta `calm timeline` migrasi As-Is → To-Be; lulus `calm validate --strict` dan generate diagram SVG/Mermaid To-Be.
- [ ] **`PH-0022B` `[AGENT - Cepat]`** **Kontrak Pengukuran Dampak (*Outcome Attribution Matrix*):** Susun dokumen kontrak yang mengaitkan setiap keluaran *Insight Engine* dengan alat ukur resmi: target **IPS EPSS** (fokus pemulihan `30302`, `20501`, `20502`, `20302`), target **TPSS SPESIAL (`99,09`)**, keterisian **DSSD SIPD**, dan **26 Target RPJMD 2025–2029**.
- [ ] **`PH-0022C` `[AGENT - Cepat]`** **Skema Kontrak Konteks Pakar (`expert-context.schema.json`) & GitHub Actions CI Gate (`.github/workflows/`):** Buat JSON Schema wajib untuk seluruh berkas konteks pakar lapangan, plus workflow CI otomatis yang menjalankan `calm validate`, validasi JSON kamus/crosswalk, dan uji anti-leak portabilitas pada setiap PR.
- [ ] **`PH-0023` `[HYBRID]`** **Review Hukum & Tata Kelola To-Be:** Arsitek Sistem (BPS Mempawah) memvalidasi desain CALM To-Be terhadap UU 16/1997, Perpres 39/2019, UU PDP 27/2022, kesiapan transisi UU SDI & RUU Statistik, serta batas kewenangan BPS vs Walidata.

---

## Wave 2B: Lapisan Interoperabilitas Data (*Vertical Slice Architecture*)

- [ ] **`PH-0024` `[AGENT - Cepat]`** Siapkan kerangka kode VSA di `src/features/`, boundary linter deterministik (melarang impor lintas-slice), dan test harness paralel (`bun test`).
- [ ] **`PH-0025` `[AGENT - Cepat]`** Bangun slice `ckan-mempawah-connector`: klien CKAN Action API (`satudata.mempawahkab.go.id`) dengan caching metadata, deteksi perubahan per resource, dan normalisasi bug `package_count=0`.
- [ ] **`PH-0026` `[AGENT - Cepat]`** Bangun slice `ckan-kalbar-connector`: klien `data.kalbarprov.go.id` (eksploitasi CKAN DataStore SQL API untuk komparasi antar-14 kab/kota di Kalbar).
- [ ] **`PH-0027` `[AGENT]`** Bangun slice `bps-webapi-connector` & `djpk-fiscal-connector`: klien `webapi.bps.go.id` (domain `6104`, `6100`, `0000`, injeksi `BPS_WEBAPI_KEY` via env/Infisical) serta pengambil data realisasi APBD/TKDD `djpk.kemenkeu.go.id`.
- [ ] **`PH-0028` `[AGENT - Cepat]`** Bangun slice `sdmx-and-sdsn-adapter`: pemeta DSD/Codelist SDMX + kamus lokal **`sds/*.json` (`1.182` SDS, `648` konsep, `164` klasifikasi)** dan peta kolom **DSSD SIPD e-Walidata** ke skema observasi kanonis (`REF_AREA`, `TIME_PERIOD`, `INDICATOR_ID`, `UNIT`, `OBS_VALUE`).
- [ ] **`PH-0029` `[AGENT - Cepat]`** Bangun slice `tabular-normalizer`: parser deterministik XLSX/CSV/XLS berdasar temuan `PH-0013C` (*multi-row header*, *merged cells*, angka Indonesia, `XLS` lawas) terhubung langsung ke **crosswalk 10-digit** (`Jongkat ↔ SIANTAN`, `Sungai ↔ SEI`, `Wajok ↔ Wajo`).
- [ ] **`PH-0030` `[AGENT - Cepat]`** Bangun slice `data-quality-profiler`: audit otomatis per dataset (kelengkapan, konsistensi format, ketepatan waktu terhadap jadwal ROMANTIK -> indikator EPSS `20302`, serta kelayakan metadata SDSN).
- [ ] **`PH-0031` `[AGENT - Cepat]`** Bangun slice `local-analytical-store`: DuckDB / `bun:sqlite` untuk *cross-join* cepat data BPS + Kalbar + DJPK + 23 OPD Mempawah + 67 Desa.
- [ ] **`PH-0032` `[AGENT]`** Uji integrasi *end-to-end* Wave 2B lintas sumber nyata (nol mock pada jalur inti; uji terisolasi di CI dengan kontrak terverifikasi).

---

## Wave 3: Lapisan Konteks Pakar, Guardrails, & Pilot Insight OPD Mempawah

- [ ] **`PH-0033` `[AGENT - Cepat]`** Bangun slice `expert-context-resolver`: pengindeks otomatis `docs/references/` + `pakar-lapangan/` (`expert-context.schema.json`) yang mengikat konteks pakar & regulasi sebelum kueri analitik dijalankan.
- [ ] **`PH-0034` `[AGENT - Cepat]`** Bangun slice `statistical-guardrails` + ***Golden Eval Suite***: penegak deterministik aturan **`RSE <= 25%` / `25–50%` / `>50% NA`**, batas **`CI`**, larangan agregasi lintas definisi, peringatan *break-in-series*, serta blokir klaim kausal tanpa desain kausal.
- [ ] **`PH-0035` `[AGENT - Cepat]`** Bangun slice `insight-synthesizer`: generator **Paket Insight Actionable** terstruktur (temuan + selisih vs target RPJMD 2025–2029, bukti tabel/angka ber-citation, catatan RSE/keterbatasan, dan rekomendasi aksi OPD/Bupati).
- [ ] **`PH-0036` `[AGENT - Cepat]`** Bangun slice `gsbpm-epss-feedback-generator`: setiap analisis otomatis menghasilkan lampiran draf bukti EPSS yang sebelumnya lemah (`20501` kepatuhan konsep/klasifikasi, `20502` uji konsistensi logis antarvariabel, `30302` narasi analisis deskriptif) beserta temuan celah GSBPM OPD.
- [ ] **`PH-0037` `[HYBRID]`** **Pilot Insight #1 (`BPKAD` — Lokus Emas 2028):** Gabungkan 3 dataset awal BPKAD + APBD/DJPK + target RPJMD `IPKD` -> tunjukkan celah publikasi & dampak efisiensi belanja daerah; validasi bersama pakar BPKAD & BPS.
- [ ] **`PH-0038` `[HYBRID]`** **Pilot Insight #2 (`DPMPTSPKUKM` — Lokus Emas 2028):** Gabungkan 25 dataset perizinan/NIB + target RPJMD `Realisasi Investasi PMA/PMDN` (`4,88–5,02 T`) + PDRB BPS -> validasi bersama DPMPTSPKUKM & BPS.
- [ ] **`PH-0039` `[HYBRID]`** **Pilot Insight #3 (`Dinkes-PPKB` & `RSUD dr. Rubini`):** Konsolidasi 160 dataset kesehatan + target RPJMD `Stunting` (`18,8% → 14,0%`) & `UHH` + uji konsistensi `K1/K4` & `BOR/BTO`.
- [ ] **`PH-0040` `[HYBRID]`** **Pilot Insight #4 (`Disperindagnaker` & `DINSOSPPPAPMPEMDES`):** Sandingkan data pencari kerja AK-1 + `Sakernas` untuk indikator RPJMD yang disorot (**Tingkat Pengangguran Terbuka `6,57% → 6,16%`**) serta profil kemiskinan/DTSEN.
- [ ] **`PH-0041` `[HYBRID]`** **Pilot Insight #5 (`Distan KPKP`, `DPUPR`, `Disperkimtan`):** Pangan/padi vs inflasi/PDRB, jalan mantap (`41,9% → 48,32%`), dan RTLH.

---

## Synchronization Gate 2 (`SG-02`): Validasi Eksekutif & Pembuktian Nilai OPD

- [ ] **`PH-0042` `[HUMAN - Kerja Sama]`** Presentasikan **Pilot Insight #1–#5** dalam Forum Satu Data Kabupaten Mempawah (Bapperida, Diskominfo, Kepala OPD) untuk membuktikan nilai guna nyata dari data mereka dan mengikat komitmen perbaikan bisnis proses.
- [ ] **`PH-0043` – `PH-0050` `[HYBRID]`** Kalibrasi ulang prioritas pertanyaan kebijakan, perbaiki kualitas visualisasi/narasi, integrasikan ekspor DSSD `SIPD e-Walidata` yang diperoleh dari `PH-0016`, dan perluas cakupan ke seluruh 23 OPD Mempawah.
