# Fase `PH-0051` – `PH-0100`: Koordinator Pembinaan 2027, Lokus Emas 2028, Desa Cantik, & Replikasi Regional

**Rentang Waktu Estimasi:** Bulan 5–15 (`2027 Q2 – 2028 Q3`)  
Fokus gelombang ini adalah mengoperasionalkan sistem insight sebagai mesin pendampingan terukur bagi tugas **Koordinator Pembinaan Statistik Sektoral Tahun 2027**, mengejar **Lokus Emas EPSS 2028**, menjangkau tingkat kecamatan & desa, serta menguji replikasi lintas kabupaten/kota di Kalimantan Barat.

---

## Wave 4: Operasionalisasi Koordinator Pembinaan Statistik Sektoral 2027 & Siklus EPSS 2028

- [ ] **`PH-0051` `[AGENT - Cepat]`** Bangun modul **EPSS Readiness & Evidence Mapper (38 Indikator)** yang menelusuri kelengkapan eviden tiap OPD pada 5 Domain (`Perban BPS No. 3/2022`), dengan fokus membasmi 10 indikator skor 1 tahun 2026 (`20201`, `20301`, `20302`, `20501`, `20502`, `30302`, `40102`, `40103`, `40302`, `50103`, `50301`).
- [ ] **`PH-0052` `[AGENT - Cepat]`** Bangun generator **OPD Data Quality, Metadata & IPS/TPSS Scorecard** otomatis (menggabungkan kesehatan file CKAN Bank Oneda + ketepatan rilis ROMANTIK + keterisian INDAH + skor LK-01 SDSN).
- [ ] **`PH-0053` `[HUMAN - Kerja Sama]`** Susun & sahkan Kalender Pembinaan Statistik Sektoral Kabupaten Mempawah 2027 bersama **Bapperida**, **Diskominfo**, dan 23 OPD, dengan prioritas awal pada **4 OPD yang belum mengisi LK-01** (`dinsospppapmpemdes`, `dinas-perpustakaan-dan-kearsipan`, `badan-perencanaan-pembangunan-daerah`, `sekretariat-daerah`) dan **2 Lokus Emas 2028** (`BPKAD`, `DPMPTSPKUKM`). Kalender disusun dengan **menempelkan** sesi pembinaan pada acara rutin yang sudah ada (peta kegiatan rutin, `EA-09`), bukan menambah agenda baru.
- [ ] **`PH-0054` `[HYBRID]`** Gelar pembinaan tematik per klaster OPD (Pemerintahan, Sosial, Infrastruktur/Lingkungan, Ekonomi) menggunakan **Scorecard + Contoh Insight Nyata** masing-masing OPD (mendorong kesadaran *"data rapi = kebijakan tepat = beban lapor berkurang"*).
- [ ] **`PH-0055` `[HUMAN - Pendampingan]`** Dampingi operator OPD mengeksekusi perbaikan hulu GSBPM: pendaftaran kegiatan di **ROMANTIK v3**, pelaporan **MS-Keg/Var/Ind** di **INDAH**, sinkronisasi DSSD **SIPD e-Walidata ↔ Bank Oneda**, dan pemantauan aliran data 21 kelompok di **SPESIAL** (target **TPSS `99,09`**).
- [ ] **`PH-0056` `[AGENT - Cepat]`** Pengukuran Dampak Objektif Pra vs Pasca Pembinaan: hitung persentase penurunan inkonsistensi format (`csv`/`xlsx`/`XLS`), kenaikan ketepatan waktu rilis terhadap target ROMANTIK (`20302`), serta peningkatan jumlah dataset terstruktur di Bank Oneda (terutama lonjakan publikasi `BPKAD` dari baseline 3 dataset).
- [ ] **`PH-0056B` `[HYBRID]`** Susun **Paket Eviden Dampak** untuk siklus **KUA-PPAS 2028 (Jul–Agu 2027)** dan **RKPD 2029 (Jan–Jun 2028)**: skor IPS/EPSS, ketepatan rilis, dan jam-orang yang dihemat (`PH-0019H`), sebagai dasar menjustifikasi program *Penyelenggaraan Statistik Sektoral* di RKPD/APBD (IPS adalah indikator RKPD pada `Permendagri 14/2026`).
- [ ] **`PH-0057` – `PH-0070` `[HYBRID / HUMAN - Siklus Tahunan]`** Eksekusi pendampingan triwulanan 2027 hingga persiapan Pleno & Interviu EPSS 2028 (simulasi IPS menuju predikat optimal, kurasi paket bukti *Lokus Emas* `BPKAD` & `DPMPTSPKUKM`, verifikasi lembar checklist Walidata `40103`, serta dokumentasi hasil di Forum SDI).

---

## Wave 5: Tingkatan Kecamatan, 67 Desa/Kelurahan (*Desa Cantik*), & Replikasi Regional Kalbar

- [ ] **`PH-0071` `[HUMAN - Kerja Sama]`** Koordinasikan pelibatan **9 Kecamatan** (sebagai *Walidata Pendukung* per Perbup 70/2020 Pasal 7 ayat 2) dan 67 Pemerintah Desa/Kelurahan dalam ekosistem *Desa Cantik* serta pemutakhiran *Kecamatan Dalam Angka*.
- [ ] **`PH-0072` `[AGENT - Cepat]`** Rancang skema paket data akar rumput terstandar pada `04-desa-kelurahan/61.02-mempawah/<kode-kec>/<kode-desa>/` bertumpu pada `master-kode-wilayah-10digit.json` dan integrasi profil Prodeskel / SDGs Desa / DTSEN (dengan kontrol ketat anonimitas `UU PDP 27/2022`).
- [ ] **`PH-0073` – `PH-0078` `[HYBRID]`** Uji coba sintesis insight tingkat desa pada desa binaan *Desa Cantik* (`Sejegi`, `Pasir Palembang`, `Pasir Wan Salim`, `Sungai Bakau Kecil`, dan perluasan 2027): analisis layanan dasar, ketepatan sasaran bansos/kemiskinan ekstrem, serta komoditas/potensi desa.
- [ ] **`PH-0079` – `PH-0090` `[AGENT / HYBRID]`** **Replikasi Lintas Wilayah Kalimantan Barat:** Tambahkan konfigurasi wilayah provinsi & kab/kota lain (`61.01` Sambas, `61.71` Pontianak, dst.) di `docs/references/02-provinsi/` & `03-kabupaten-kota/` dan `actor-registry.json` tanpa mengubah kode mesin inti, memanfaatkan *benchmark* 15.204 dataset `data.kalbarprov.go.id`.
- [ ] **`PH-0091` – `PH-0100` `[AGENT / HUMAN]`** **Konektor SDMX Nasional Penuh & Sinkronisasi Gate 3 (`SG-03`):** Saat layanan SDMX BPS RI dibuka/distabilkan lintas domain, aktifkan penarikan *Data Structure Definition (DSD)* dan *Dataflow* otomatis; lakukan audit dampak bersama BPS Prov. Kalbar dan Bapperida/Diskominfo Mempawah sebagai pembuktian *portabilitas* sebelum skala nasional (`Wave 6`).
