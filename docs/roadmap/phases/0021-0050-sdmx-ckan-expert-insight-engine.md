# Fase `PH-0021` – `PH-0050`: Arsitektur To-Be, Konektor SDMX/CKAN/WebAPI, & Agentic Insight Engine

Prasyarat: Baseline `PH-0020` disetujui. Setiap perubahan arsitektur dan modul kode wajib mengikuti **CALM-First Rule** (`calm validate --strict`) dan **Vertical Slice Architecture (VSA)**.

---

## Wave 2: Desain CALM To-Be & Lapisan Interoperabilitas Data

- [ ] **`PH-0021` `[AGENT]`** Rancang CALM Pattern & Controls (`architecture/patterns/`) untuk arsitektur **To-Be** (menetapkan kontrak node konektor, lapisan semantik SDMX-aligned, penyuntikan konteks pakar, dan audit trail insight).
- [ ] **`PH-0022` `[AGENT]`** Susun model arsitektur **To-Be** (`architecture/to-be/sistem-insight-mempawah-to-be.architecture.json`) serta `calm timeline` dari As-Is menuju To-Be; lulus `calm validate --strict`.
- [ ] **`PH-0023` `[HYBRID]`** Review arsitektur To-Be oleh Arsitek Sistem (BPS Mempawah): validasi kesesuaian hukum (UU 16/1997, Perpres 39/2019, kerahasiaan data individu).
- [ ] **`PH-0024` `[AGENT]`** Siapkan kerangka kode VSA di `src/features/` beserta boundary linter dan test harness paralel (`bun test`).
- [ ] **`PH-0025` `[AGENT]`** Bangun slice `ckan-mempawah-connector`: klien CKAN Action API (`satudata.mempawahkab.go.id/api/3/action/*`) dengan caching etag/modified, retry, dan pengunduhan resource `XLSX`/`CSV`/`XLS` terverifikasi.
- [ ] **`PH-0026` `[AGENT]`** Bangun slice `ckan-kalbar-connector`: konektor ke `data.kalbarprov.go.id` (memanfaatkan CKAN DataStore SQL API untuk data pembanding antar-kabupaten se-Kalbar).
- [ ] **`PH-0027` `[AGENT]`** Bangun slice `bps-webapi-connector`: klien `webapi.bps.go.id` dengan injeksi `BPS_WEBAPI_KEY` via environment variable, mendukung domain `6104`, `6100`, dan `0000`.
- [ ] **`PH-0028` `[AGENT]`** Bangun slice `sdmx-adapter`: pemeta DSD/Codelist/Dataflow (format SDMX-JSON/XML maupun skema SDSN-INDAH) ke model observasi kanonis (`REF_AREA`, `TIME_PERIOD`, `INDICATOR_ID`, `UNIT`, `OBS_VALUE`).
- [ ] **`PH-0029` `[AGENT]`** Bangun slice `tabular-normalizer`: parser deterministik `XLSX`/`CSV`/`XLS` heterogen dari Bank Oneda menjadi tabel normal bertipe dengan deteksi anomali header, tipe angka, dan kode wilayah (`61.02` / `6104` / 67 desa).
- [ ] **`PH-0030` `[AGENT]`** Bangun slice `data-quality-profiler`: penilai kualitas dataset OPD otomatis (kelengkapan kolom, konsistensi format, ketepatan waktu rilis, kesesuaian kode referensi, kelengkapan metadata).
- [ ] **`PH-0031` `[AGENT]`** Bangun slice `local-analytical-store`: penyimpanan analitik terstruktur lokal (DuckDB/SQLite via `bun:sqlite`) untuk join cepat lintas dataset BPS + Kalbar + OPD Mempawah.
- [ ] **`PH-0032` `[AGENT]`** Uji integrasi end-to-end Wave 2 (data nyata Mempawah dari 3+ OPD + WebAPI BPS) dengan verifikasi skema dan nol error.

---

## Wave 3: Lapisan Konteks Pakar & Agentic Insight Engine (Pilot OPD)

- [ ] **`PH-0033` `[AGENT]`** Bangun slice `expert-context-resolver`: pengindeks `docs/references/` (regulasi, metadata SDSN/MS-Var, catatan pakar lapangan) yang menempelkan guardrails metodologi pada setiap indikator/dataset.
- [ ] **`PH-0034` `[AGENT]`** Bangun slice `statistical-guardrails`: aturan anti-halusinasi & anti-salah-tafsir bagi coding agent (mis. larangan agregasi lintas metode berbeda, peringatan *break in series*, larangan klaim kausal tanpa desain kausal, validasi batas sampel survei).
- [ ] **`PH-0035` `[AGENT]`** Bangun slice `insight-synthesizer`: orkestrator yang menerima pertanyaan kebijakan + data terstruktur + konteks pakar -> menghasilkan paket **Actionable Insight** (temuan terukur, bukti angka & sumber, keterbatasan data, dan rekomendasi aksi OPD/Kepala Daerah).
- [ ] **`PH-0036` `[AGENT]`** Bangun slice `gsbpm-feedback-generator`: generator otomatis *Rekomendasi Perbaikan Proses Bisnis* per OPD berdasarkan kendala yang ditemukan saat analisis (menghubungkan masalah kualitas data ke fase GSBPM & indikator EPSS).
- [ ] **`PH-0037` `[HYBRID]`** **Pilot Insight #1 (Kesehatan / Stunting / KB):** Gabungkan dataset Dinkes PPKB Mempawah + data BPS + konteks pakar lapangan -> hasilkan insight spasial/tren & rekomendasi intervensi; validasi bersama pakar Dinkes & BPS.
- [ ] **`PH-0038` `[HYBRID]`** **Pilot Insight #2 (Pertanian, Ketahanan Pangan & Perikanan):** Gabungkan dataset Dinas Pertanian KP & Perikanan + data BPS/Kalbar + konteks penyuluh -> validasi bersama OPD terkait.
- [ ] **`PH-0039` `[HYBRID]`** **Pilot Insight #3 (Sosial, Pemberdayaan Desa & Kemiskinan):** Gabungkan dataset DINSOSPPPAPMPEMDES + profil desa + indikator kemiskinan/IPM BPS -> validasi bersama OPD & BPS.
- [ ] **`PH-0040` `[HYBRID]`** **Pilot Insight #4 (Ketenagakerjaan, Perdagangan & IKM):** Gabungkan dataset Disperindagaker + Sakernas/PDRB BPS -> validasi bersama OPD terkait.
- [ ] **`PH-0041` `[HUMAN]`** Presentasikan hasil **Pilot Insight #1–#4** dalam forum internal / Forum Satu Data Mempawah kepada kepala OPD untuk membuktikan bahwa data mereka menghasilkan manfaat langsung bagi pengambilan keputusan.
- [ ] **`PH-0042` `[HYBRID]`** Kumpulkan umpan balik pimpinan daerah & OPD pasca-presentasi `PH-0041`, lalu perbarui prioritas metrik dan daftar pertanyaan kebijakan di `pakar-lapangan/`.
- [ ] **`PH-0043` – `PH-0050` `[AGENT / HYBRID]`** Iterasi penyempurnaan *Insight Engine* (pengurangan noise visual, peningkatan akurasi kutipan bukti, automasi laporan bulanan/triwulanan untuk 10+ OPD tambahan, serta integrasi dashboard ringkas berbasis metrik terukur).
