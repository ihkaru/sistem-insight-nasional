# Baseline EPSS 2026 & Strategi Pembinaan Kab. Mempawah 2026–2028

Terakhir dikurasi: `2026-12-04` (sumber empiris: arsip resmi evaluasi EPSS 2026 & roadmap Pembinaan Statistik Sektoral 2026 Kab. Mempawah di `knowledge-base`).

> [!IMPORTANT]
> **Pembaruan 2026-12-05 (klaim praktisi, belum diarsipkan).** Penyusun menyatakan nilai final **EPSS 2026 sudah keluar**: pada **EPSS 2024** Pemda Mempawah meraih IPS **2,79** (**peringkat 1 se-Kalbar**), lalu pada **EPSS 2026** IPS naik menjadi **2,90** tetapi **peringkat turun menjadi 8 se-Kalbar**. Skor `2,558` dan daftar 10 indikator bernilai 1 di bawah berasal dari arsip evaluasi tahap pleno provinsi EPSS 2026 sebelum hasil final keluar dan **belum direkonsiliasi per indikator** dengan hasil final `2,90`. Skor naik tetapi peringkat turun menandakan kabupaten/kota lain melesat lebih cepat, sehingga target EPSS 2028 perlu dinyatakan dalam skor **dan** peringkat. Persiapan **EPSS 2028** bertumpu pada **bukti dukung yang dibuat pada tahun 2026 dan 2027** dengan lokus prioritas **BPKAD** dan **DPMPTSP-UKM**. Rincian hasil final 38 indikator dan peringkat lengkap Kalbar dicari lewat `PH-0019T`. Data terstruktur: [`epss-hasil-praktisi.json`](../snapshot-data/epss-hasil-praktisi.json).

---

## 1. Kondisi Baseline EPSS 2026 Pemerintah Kabupaten Mempawah
- **Nilai Indeks Pembangunan Statistik (IPS) 2026:** **2,558 (Predikat: Cukup)**
- **Dua Lokus Kegiatan yang Dinilai pada Siklus 2024/2026:**
  1. **Dinas Kesehatan, Pengendalian Penduduk dan KB (Dinkes-PPKB):** Kompilasi Data Profil Kesehatan Kabupaten Mempawah.
  2. **Dinas Perindustrian, Perdagangan dan Tenaga Kerja (Disperindagnaker):** Kompilasi Data Pedagang Pasar Rakyat & Data Pencari Kerja.
- **Keunggulan Mempawah di Tingkat Provinsi Kalimantan Barat:**
  - `10101` (**Standar Data Statistik**): **Nilai 4** *(tertinggi se-Kalbar)*.
  - `50303` (**Pemanfaatan Big Data**): **Nilai 3** *(satu-satunya kabupaten di Kalbar pada siklus tersebut yang mencapai Nilai 3)*.
  - `30301` (**Pengolahan Data**): **Nilai 3** *(naik dari Nilai 1 pada 2024)*.

---

## 2. Sepuluh Indikator Kritis (Nilai 1 pada Pleno Provinsi Sept 2026)

| Kode | Nama Indikator | Domain | Akar Masalah Teramati | Peran Sistem Insight Nasional |
|---|---|---|---|---|
| `20201` | Penilaian Akurasi Data | Kualitas Data | Belum ada bukti pemeriksaan kelengkapan, duplikasi, & cleaning | Otomasi *Data Quality Profiler* & laporan verifikasi |
| `20301` | Penjaminan Aktualitas Data | Kualitas Data | Jeda rilis tanpa klausul batas waktu di KAK | Monitoring jadwal rilis & pengingat KAK ($\le 6$ bulan) |
| `20302` | Pemantauan Ketepatan Waktu Diseminasi | Kualitas Data | Tidak ada Advance Release Calendar (ARC) & checklist realisasi | Dashboard jadwal rilis vs tanggal publikasi aktual CKAN |
| `20501` | Keterbandingan Data | Kualitas Data | Tidak menyajikan seri 3–5 tahun atau perbandingan antarkecamatan | Join otomatis seri historis & agregasi spasial 9 kecamatan |
| `20502` | Konsistensi Statistik | Kualitas Data | Tidak ada berita acara rekonsiliasi jika angka berbeda antar-instansi | Deteksi silang konsistensi OPD vs BPS/BPJS/RSUD |
| `30302` | **Analisis Data** | Proses Bisnis | Publikasi hanya berupa "tabel buta" tanpa narasi tren, korelasi, & *disclosure control* | **Inti Coding Agent Insight Engine:** menghasilkan ulasan tren, perbandingan spasial, & rekomendasi kebijakan ber-guardrails |
| `40102` | Netralitas & Objektivitas Metodologi | Kelembagaan | Ketiadaan pakta netralitas & transparansi metode di KAK | Template bukti dukung metodologi |
| `40103` | Penjaminan Kualitas Data (Walidata) | Kelembagaan | Belum ada SOP quality gate & lembar verifikasi Walidata | *Quality Gate Checklist* otomatis bagi Diskominfo |
| `50103` | Sosialisasi & Literasi Statistik | Statistik Nasional | Kurangnya dokumentasi literasi & diseminasi rilis | Publikasi *insight* ringkas yang mudah dipahami OPD & publik |
| `50301` | Perencanaan Pembangunan Statistik | Statistik Nasional | Belum ada Rencana Aksi SDI jangka menengah | Peta jalan terukur terintegrasi |

---

## 3. Strategi Pembinaan 2026–2028 & Target 2027 (Koordinator Pembinaan)

1. **Aturan Rotasi Lokus EPSS (Perban BPS No. 3/2022):**
   Lokus yang sudah dinilai (Dinkes & Disperindagnaker) tidak dipilih ulang secara berturut-turut. Untuk siklus berikutnya (**EPSS 2028**, target IPS $\ge \mathbf{3.970}$ / **Sangat Baik**), ditetapkan **2 Lokus Emas Baru**:
   - **BPKAD:** *Kompilasi Data Laporan Keuangan Pemerintah Daerah Yang Diaudit* *(catatan audit CKAN 2026-12-04: BPKAD baru memiliki 3 dataset di Bank Oneda -> prioritas tinggi!)*.
   - **DPMPTSPKUKM:** *Kompilasi Data Realisasi Pelayanan Perizinan Kabupaten Mempawah* *(25 dataset di Bank Oneda)*.
2. **Desa Cantik 2026 (Pembinaan Akar Rumput):**
   Fokus 3 wilayah Kecamatan Mempawah Timur (**Desa Pasir Palembang**, **Desa Sungai Bakau Kecil**, **Kelurahan Pasir Wan Salim**; melanjutkan Desa Sejegi 2025) dengan keluaran Monografi/Desa dalam Angka, Publikasi Potensi Desa, Metadata, dan SOP Permintaan Data.
3. **Target Kinerja Internal BPS Mempawah (`6104`):**
   Penyelarasan langsung bukti pembinaan di MCC/OPD ke aplikasi **SPESIAL (`https://spesial.web.bps.go.id/`)** untuk **TPSS** (Target IKU Satker 2026: `99.09`) dan **21 kelompok aliran data statistik sektoral**, sebagai fondasi saat memasuki peran **Koordinator Pembinaan Statistik Sektoral 2027**.
