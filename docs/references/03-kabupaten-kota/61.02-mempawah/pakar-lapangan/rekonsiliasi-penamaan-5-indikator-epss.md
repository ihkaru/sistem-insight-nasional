# Rekonsiliasi Penamaan 5 Indikator Kunci EPSS (`PH-0019I`)

> **Status:** Terverifikasi dari teks arsip repositori (`2026-12-06`).  
> **Tujuan:** Menyamakan penyebutan 5 kode indikator kritis EPSS (`20201`, `20302`, `20501`, `20502`, `30302`) di seluruh dokumen, scorecard OPD (`PH-0052`), dan pembinaan 2027 agar tidak terjadi salah rujuk saat pleno/interviu EPSS 2028.

## Tabel Rekonsiliasi Nama Baku vs Istilah Ringkas

| Kode | Domain EPSS | Nama Terverifikasi di Arsip | Sumber Verbatim Arsip | Istilah Ringkas / Fokus Bukti Sistem Insight Nasional |
| :--- | :--- | :--- | :--- | :--- |
| **`20201`** | Kualitas Data | **Penilaian Akurasi Data** | [`2026-07-03-Paparan-Persiapan-Interviu-EPSS.txt`](../../../01-nasional/materi-pelatihan/extracted/epss-2026/2026-07-03-Paparan-Persiapan-Interviu-EPSS.txt) (`3.20201. Penilaian Akurasi Data`) | Pemeriksaan kelengkapan, duplikasi, outlier MAD/Hidiroglou–Berthelot, titik ribuan, & `sin doctor` (`DOC-05`, `15`, `16`, `22`, `23`, `29`). |
| **`20302`** | Kualitas Data | **Pemantauan Ketepatan Waktu Diseminasi** | [`2026-07-03-Paparan-Persiapan-Interviu-EPSS.txt`](../../../01-nasional/materi-pelatihan/extracted/epss-2026/2026-07-03-Paparan-Persiapan-Interviu-EPSS.txt) (`1.20302. Pemantauan Ketepatan Waktu Diseminasi`) | Advance Release Calendar (ARC) & pembandingan target jadwal rilis ROMANTIK vs publikasi aktual Bank Oneda (`sin sources status`). |
| **`20501`** | Kualitas Data | **Keterbandingan Data** *(dokumen lokal Mempawah; perlu konfirmasi naskah lampiran pedoman EPSS terbaru pada `PH-0019R`)* | [`2026-epss-mempawah-baseline-dan-strategi-2028.md`](2026-epss-mempawah-baseline-dan-strategi-2028.md) | Kepatuhan konsep/klasifikasi baku (KBLI, KBJI, Permenkes, SDSN), seri historis 3–5 tahun, & faset SDMX 3.0 (`DOC-25`). |
| **`20502`** | Kualitas Data | **Konsistensi Statistik** | [`2026-07-03-Paparan-Persiapan-Interviu-EPSS.txt`](../../../01-nasional/materi-pelatihan/extracted/epss-2026/2026-07-03-Paparan-Persiapan-Interviu-EPSS.txt) (`2.20502. Konsistensi Statistik`) | Uji konsistensi internal & silang lintas-sumber: `K4 <= K1`, `ADHB/ADHK`, *convex-hull*, `anak <= induk`, `implied vs published YoY` (`DOC-19`, `21`, `24`, `26`, `27`). |
| **`30302`** | Proses Bisnis Statistik | **Analisis Data** *(dokumen lokal Mempawah; sesuai tahap GSBPM `6.2 Validate outputs` & `6.3 Interpret and explain outputs`)* | [`2026-epss-mempawah-baseline-dan-strategi-2028.md`](2026-epss-mempawah-baseline-dan-strategi-2028.md) & [`2026-bps-ri-pss-kurasi-11-modul.md`](../../../01-nasional/materi-pelatihan/2026-bps-ri-pss-kurasi-11-modul.md) | Publikasi tidak lagi "tabel buta": dilengkapi narasi tren, selisih target RPJMD, catatan RSE/ketidakpastian, & rekomendasi kebijakan (`PH-0035`, `PH-0036`). |

## Catatan Kejujuran Epistemik
- Kode `20201`, `20302`, dan `20502` telah terverifikasi verbatim dari paparan resmi interviu EPSS 2026 yang diarsipkan di repo.
- Kode `20501` dan `30302` merujuk pada baseline lokal Mempawah dan modul pembinaan PSS; verifikasi naskah lampiran pedoman teknis penilaian IPS tetap ditautkan ke `PH-0019R` (`[HUMAN]`).
