# Fase `PH-0051` – `PH-0100`: Pembinaan Statistik Sektoral 2027, EPSS, Desa Cantik, & Skala Nasional

Fokus gelombang ini adalah menjadikan sistem insight sebagai **akselerator terukur Pembinaan Statistik Sektoral 2027**, memperluas jangkauan ke 67 desa/kelurahan (Desa Cantik), dan menguji portabilitas arsitektur ke daerah lain serta adaptasi perubahan regulasi (RUU Statistik).

---

## Wave 4: Operasionalisasi Pembinaan Statistik Sektoral 2027 & Siklus EPSS

- [ ] **`PH-0051` `[AGENT]`** Bangun modul **EPSS Readiness & Evidence Mapper** yang memetakan bukti artefak tiap OPD terhadap **5 Domain, 19 Aspek, dan 38 Indikator EPSS** (Perban BPS No. 3/2022).
- [ ] **`PH-0052` `[AGENT]`** Bangun generator **OPD Data Quality & IPS Gap Scorecard** otomatis dari data Bank Oneda + status ROMANTIK/INDAH.
- [ ] **`PH-0053` `[HUMAN]`** Tetapkan jadwal pembinaan statistik sektoral Kabupaten Mempawah tahun 2027 bersama Bapperida, Diskominfo (Walidata), dan seluruh 23 OPD.
- [ ] **`PH-0054` `[HYBRID]`** Jalankan siklus pembinaan batch per klaster OPD (Sosial, Ekonomi, Infrastruktur/Lingkungan, Pemerintahan) dengan menunjukkan *scorecard* + contoh *insight* khusus masing-masing OPD.
- [ ] **`PH-0055` `[HUMAN]`** Dampingi operator OPD melakukan perbaikan hulu pada GSBPM: pengajuan rekomendasi kegiatan di **ROMANTIK**, pengisian **MS-Keg/MS-Var/MS-Ind** di **INDAH**, dan standardisasi format unggahan ke Bank Oneda.
- [ ] **`PH-0056` `[AGENT]`** Ukur perubahan objektif pasca-pembinaan (penurunan inkonsistensi format, ketepatan waktu rilis dataset baru, kelengkapan metadata) untuk membuktikan dampak sistem secara kuantitatif.
- [ ] **`PH-0057` – `PH-0070` `[HUMAN / HYBRID / AGENT]`** Siklus pendampingan penuh 23 OPD Mempawah menuju penilaian EPSS (verifikasi dokumen bukti dukung, simulasi skor IPS per domain, rekonsiliasi data Forum Satu Data, dan evaluasi akhir tahun 2027).

---

## Wave 5: Akar Rumput (Desa Cantik), Replikasi Wilayah, & Evolusi RUU Statistik

- [ ] **`PH-0071` `[HUMAN]`** Koordinasikan integrasi program **Desa Cantik (Desa Cinta Statistik)** bersama pemerintah kecamatan dan perangkat desa/kelurahan serta Agen Statistik Desa.
- [ ] **`PH-0072` `[AGENT]`** Siapkan template *vertical slice* tingkat desa/kelurahan (`04-desa-kelurahan/61.02-mempawah/<kode-kec>/<kode-desa>/`) untuk menangkap data profil desa & konteks lokal secara terstandar.
- [ ] **`PH-0073` `[HYBRID]`** Uji coba sintesis insight tingkat desa/kelurahan pada desa binaan Desa Cantik (mis. sinkronisasi data bantuan sosial, potensi komoditas desa, dan layanan dasar).
- [ ] **`PH-0074` – `PH-0085` `[AGENT / HYBRID]`** Replikasi pola arsitektur ke kabupaten/kota lain di Kalimantan Barat (mis. menambahkan folder `61.xx-<nama-kabkot>` tanpa mengubah kode inti), serta integrasi komparatif lintas-kabupaten melalui portal provinsi (`data.kalbarprov.go.id`).
- [ ] **`PH-0086` – `PH-0095` `[AGENT / HUMAN]`** Pengembangan konektor SDMX penuh selaras implementasi SDMX nasional BPS RI (DSD & Dataflow otomatis, pengurangan ketergantungan pada parser Excel manual).
- [ ] **`PH-0096` – `PH-0100` `[HYBRID / AGENT]`** Pembaruan `actor-registry.json`, `docs/references/01-nasional/regulasi/`, dan `calm timeline` ketika **RUU tentang Statistik** disahkan (adaptasi perubahan klasifikasi SRN/Non-SRN, kewenangan akuisisi, atau nomenklatur kelembagaan tanpa memutus sistem yang sudah berjalan).
