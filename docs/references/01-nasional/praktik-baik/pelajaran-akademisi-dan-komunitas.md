# Pelajaran dari Akademisi dan Komunitas, dan Cara Mengadopsinya di Repo Ini

> **Kejujuran bukti.** Pembacaan dilakukan lewat pencarian web pada 2026-12-04. Ringkasan hasil pencarian dibaca, tetapi sebagian halaman sumber **tidak bisa dibuka** (DPR/BAKN 403, NCCMT 403, halaman TPID BI koneksi terputus, Center for Results 406, dan satu PDF IPPA tanpa teks terbaca). Semua klaim di sini berlabel `sumber-web-sekunder` dan tidak boleh dikutip sebagai fakta hukum. Tautan yang halamannya berhasil dibuka (judul diperiksa) ditandai ✓.

## 1. Ringkasan: Apa yang Diadopsi

| # | Praktik | Sumber | Diadopsi sebagai | Roadmap |
|---|---|---|---|---|
| 1 | Rapat kinerja rutin dengan data, tatap muka, dan tindak lanjut | Behn, PerformanceStat ✓; CitiStat Baltimore | Rapat TPID dan Forum SDI sebagai "rapat angka" yang ditunggangi, bukan rapat baru | `PH-0019Q`, `PH-0035B` |
| 2 | Tata kelola kolaboratif: dialog, kepercayaan, kemenangan kecil | Ansell dan Gash 2008 (J-PART 18(4)) | Sponsor-first dan lembar bahan satu halaman | `PH-0019Q` |
| 3 | Mengomunikasikan ketidakpastian statistik | UK Analysis Function ✓, ONS ✓ | Label keandalan A/B/C dan bahasa "belum bisa dibedakan dari fluktuasi sampling" | `PH-0036C` |
| 4 | Respons cepat bukti kebijakan bertingkat | McMaster Health Forum ✓ | Protokol T1/T2/T3 | `PH-0041D` |
| 5 | Verifikasi sasaran DTSEN: cek lapangan, musyawarah, usul/sanggah | Ringkasan DPR/BAKN dan pemberitaan (tidak dapat dibuka) | Pra-cek desil agregat dan status sementara | `PH-0041C` |
| 6 | Pembukaan data dengan pernyataan kualitas dan konteks | OECD open data (sekunder) | Gerbang kesiapan rilis | `PH-0036C` |
| 7 | Praktik pengendalian inflasi daerah | BI (4K, GNPIP, rapat tingkat tinggi, PIHPS ✓) | Lembar bahan TPID dan acuan HAP/HET | sudah berjalan |
| 8 | Evaluasi dampak investasi regional | Sintetis kontrol, DiD, uji plasebo (literatur) | Syarat rancangan kausal sebelum klaim sebab | `RISK-07` |
| 9 | Belanja daerah menumpuk di akhir tahun | Pemberitaan | Jalur B2, menunggu data realisasi | tertunda |

## 2. Rincian

### 2.1 PerformanceStat / CitiStat
- **Isi:** rapat rutin pimpinan yang memakai data, bertatap muka, dan menindaklanjuti. Behn (Harvard Kennedy School) menyebut ini strategi kepemimpinan, bukan perangkat lunak.
- **Pelajaran:** alat ukur saja tidak mengubah hasil. Yang bekerja adalah ritme rapat dan tindak lanjutnya.
- **Adaptasi:** repo tidak membuat dasbor. Repo menyiapkan satu halaman bahan untuk rapat yang sudah ada.

### 2.2 Tata kelola kolaboratif (Ansell dan Gash 2008)
- **Isi:** tinjauan 137 kasus. Faktor kunci: dialog tatap muka, kepercayaan, kepemimpinan yang memfasilitasi, dan kemenangan kecil yang membangun siklus positif. Sitasi diyakini benar (J-PART 18(4), doi:10.1093/jopart/mum032), artikel penuh tidak dibuka.
- **Pelajaran:** menguatkan pengalaman lapangan bahwa kolaborasi dimulai dari obrolan tatap muka.
- **Adaptasi:** repo menghasilkan "kemenangan kecil" yang bisa dibawa ke obrolan (lembar TPID), dan mencatat reaksinya.

### 2.3 Ketidakpastian estimasi kecil-area
- **Isi:** tampilkan ketidakpastian sejak awal, beri tingkat keandalan, hindari "tidak berubah", dan utamakan tren multi-tahun dibanding perbandingan dua titik.
- **Adaptasi:** kolom keandalan pada tiap dosier. Aturan label A/B/C ditetapkan bersama ahli sampling BPS, belum ada angka batasnya.

### 2.4 Respons cepat bertingkat (McMaster)
- **Isi:** layanan respons dengan tingkat 3, 10, dan 30 hari kerja, format jawaban bertahap, dan tanpa rekomendasi kebijakan karena penilaian nilai milik pengambil keputusan. Rincian "1:3:25" tidak diverifikasi dan tidak dipakai.
- **Adaptasi:** tiga tingkat 12 jam, 3 hari, 10 hari. Rekomendasi tetap ditulis tetapi pemilik keputusan jelas.

### 2.5 Verifikasi sasaran DTSEN
- **Isi (sekunder):** desil 1 sampai 10, kesalahan inklusi dan eksklusi, cek lapangan, musyawarah desa/kelurahan, usul/sanggah, serta usulan agar hasil bersifat sementara selama cek lapangan.
- **Adaptasi:** pilot hanya agregat di enklave dengan batas sel minimum, keluaran berupa daftar periksa lapangan.

### 2.6 Keterbukaan data
- **Isi (sekunder):** terbitkan disertai pernyataan kualitas dan narasi konteks, kelola risiko alih-alih menghindari risiko, dan cari juara keterbukaan data.
- **Adaptasi:** gerbang kesiapan rilis, dengan OPD yang sudah baik pada EPSS sebagai juara awal.

### 2.7 Inflasi daerah
- **Isi (sekunder):** strategi 4K (keterjangkauan harga, ketersediaan pasokan, kelancaran distribusi, komunikasi efektif), GNPIP, rapat tingkat tinggi yang dipimpin kepala daerah, operasi pasar, dan PIHPS sebagai data harga.
- **Adaptasi:** lembar bahan TPID mingguan sudah menjadi irisan pertama.

### 2.8 Evaluasi investasi regional
- **Isi:** sintetis kontrol, difference-in-differences, uji plasebo, efek limpahan, serta kehati-hatian terhadap revisi tahun dasar BPS.
- **Adaptasi:** repo hanya menyediakan gambaran deskriptif cepat. Klaim sebab menunggu rancangan.

## 3. Yang Tidak Diadopsi
- **Dasbor baru:** bertentangan dengan EA-09 (tunggangi, jangan tambah).
- **Pencocokan individu desil di repo:** privasi dan kesalahan eksklusi, hanya agregat.
- **Angka presisi dari ringkasan yang belum bisa dibuka:** tidak dipakai sebagai fakta.

## 4. Tautan yang Berhasil Dibuka ✓
- Behn, *The PerformanceStat Potential*: https://www.hks.harvard.edu/publications/performancestat-potential-leadership-strategy-producing-results
- UK Analysis Function: https://analysisfunction.civilservice.gov.uk/policy-store/communicating-uncertainty-and-change-guidance-for-official-statistics-producers/
- ONS: https://blog.ons.gov.uk/2024/03/25/communicating-uncertainty-how-to-better-understand-an-estimate/
- McMaster Health Forum: https://www.mcmasterforum.org/find-global-evidence/overview
- Bank Indonesia PIHPS: https://www.bi.go.id/hargapangan/TabelHarga/PasarTradisionalDaerah
