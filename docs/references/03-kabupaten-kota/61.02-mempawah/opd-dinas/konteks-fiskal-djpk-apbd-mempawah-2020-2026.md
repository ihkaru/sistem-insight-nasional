# Konteks Fiskal Daerah Kabupaten Mempawah (SIKD DJPK Kemenkeu 2020–2026)

> **Fase Roadmap:** `PH-0013D` (`[AGENT - Cepat]`, P0-Kritis)  
> **Tanggal Penarikan Terverifikasi:** `2026-12-05`  
> **Sumber Primer:** Portal SIKD Direktorat Jenderal Perimbangan Keuangan Kementerian Keuangan (`https://djpk.kemenkeu.go.id/portal/data/apbd` dan `/portal/data/tkdd`), entitas kanonis `nat-fiscal-authority`.  
> **Arsip Data Terstruktur:** [`konteks-fiskal-djpk-apbd-mempawah-2020-2026.json`](konteks-fiskal-djpk-apbd-mempawah-2020-2026.json) *(memuat checksum `SHA-256` per berkas tahunan dan seluruh rincian akun APBD & TKDD)*.

---

## 1. Temuan Penting Nomenklatur & Rekonsiliasi Sumber Hulu

1. **Alias Historis di SIKD DJPK (`provinsi=14`, `pemda=05`):**
   - Hingga TA `2026`, portal SIKD DJPK Kemenkeu masih melabeli kode pemda `14/05` sebagai **`Kab. Pontianak`** (nama sebelum perubahan nomenklatur menjadi Kabupaten Mempawah melalui PP Nomor 58 Tahun 2014). Kota Pontianak menggunakan kode `14/09`.
   - Alias `"Kab. Pontianak"` dan `"djpk:14-05"` telah didaftarkan ke `geo_units.historical_aliases` pada database sentral PostgreSQL 16 (`geo-6104`) agar tidak terjadi kegagalan pencocokan wilayah lintas instansi (`EA-01`).
2. **Keanehan Format Endpoint Resmi DJPK (`DJPK-Q2`):**
   - Endpoint `/portal/csv_apbd` dan `/portal/csv?type=tkdd` sesungguhnya mengembalikan berkas **Excel 2003 SpreadsheetML XML** (`<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet">`), bukan CSV teks polos.
   - Berkas APBD mengulang beberapa baris kategori/subkategori secara berurutan (wajib deduplikasi), sedangkan berkas TKDD menyajikan nominal sebagai teks berakhiran satuan miliar koma Indonesia (mis. `856,77 M`).
3. **Verifikasi Silang dengan BPKAD di Bank Oneda (TA 2022):**
   - Perbandingan langsung terhadap berkas `Jumlah-Pendapatan-Daerah-Kabupaten-Mempawah-Tahun-2022.csv` milik BPKAD di Bank Oneda membuktikan kesesuaian data SIKD DJPK:
     - **Pendapatan Transfer (Pusat + Antar Daerah) 2022:** Bank Oneda `Rp 883.542.992.655` vs DJPK `Rp 883.542.992.655,25` *(identik hingga satuan rupiah)*.
     - **Lain-lain Pendapatan yang Sah 2022:** Bank Oneda `Rp 11.295.776.455` vs DJPK `Rp 11.295.776.455` *(identik 100%)*.
     - **PAD 2022:** Bank Oneda `Rp 154.472.790.336` vs DJPK `Rp 154.466.054.038,56` *(selisih pembulatan/rekonsiliasi `0,004%`)*.
   - Karena arsip Bank Oneda BPKAD baru mencakup `2020–2023` (3 dataset, 19 berkas), integrasi SIKD DJPK menutup lubang fiskal **`2024–2026`** secara langsung untuk mendukung pembinaan **BPKAD (*Lokus Emas EPSS 2028*)** dan konteks tekanan efisiensi (`P7` / `RISK-19`).

---

## 2. Ringkasan Postur & Realisasi APBD Kabupaten Mempawah (2020–2026)

> [!NOTE]
> Data TA `2020–2025` merupakan realisasi penuh yang tercatat di SIKD (`periode=12`). Data TA `2026` merupakan pagu APBD dan realisasi berjalan yang diterima SIKD per `4 Desember 2026` (masih dapat berubah hingga tutup buku/audit BPK). Angka disajikan dalam **Miliar Rupiah** (dibulatkan 2 desimal; angka presisi rupiah penuh tersedia di arsip JSON).

| Tahun | Pendapatan Anggaran (M) | Pendapatan Realisasi (M) | Realisasi PAD (M) | Rasio PAD/Pend. (%) | Belanja Anggaran (M) | Belanja Realisasi (M) | Porsi Bel. Pegawai (%) | Porsi Bel. Modal (%) | Realisasi Dana Desa (M) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2020 | 1.053,33 | 976,60 | 98,62 | 10,10 | 1.031,79 | 946,29 | 41,56 | 16,77 | 66,58 |
| 2021 | 1.008,67 | 1.021,98 | 96,15 | 9,41 | 1.051,95 | 986,97 | 41,98 | 17,03 | 69,50 |
| 2022 | 1.027,00 | 1.049,30 | 154,47 | 14,72 | 1.124,02 | 1.035,89 | 40,13 | 17,03 | 59,67 |
| 2023 | 1.004,69 | 1.021,87 | 141,54 | 13,85 | 1.106,49 | 1.034,64 | 38,72 | 18,07 | 61,13 |
| 2024 | 1.120,61 | 1.196,51 | 147,45 | 12,32 | 1.206,53 | 1.265,05 | 36,69 | 23,05 | 61,44 |
| 2025 | 1.119,05 | 1.078,74 | 179,70 | 16,66 | 1.123,37 | 1.053,03 | 46,82 | 7,91 | 49,47 |
| 2026* | 930,98 | 630,84 | 163,73 | 25,95* | 948,80 | 705,46 | 55,52* *(pagu 47,55)* | 2,62* *(pagu 5,12)* | 20,00 *(pagu 20,14)* |

*\*TA 2026 adalah realisasi berjalan per 4 Desember 2026; rasio terhadap pagu anggaran (`47,55%` Belanja Pegawai dan `5,12%` Belanja Modal) mencerminkan postur APBD 2026.*

---

## 3. Penyempitan Transfer Pusat & Ruang Fiskal (`2025 → 2026`, Konteks `P7`)

Perbandingan rincian **TKDD (Transfer ke Daerah & Dana Desa)** antara TA `2025` dan TA `2026` di portal SIKD DJPK memperlihatkan kontraksi ruang fiskal pembangunan yang sangat nyata:

| Komponen TKDD | Pagu 2025 (M) | Realisasi 2025 (M) | Pagu 2026 (M) | Realisasi Berjalan 2026 (M) | Perubahan Pagu 2025→2026 |
|---|---:|---:|---:|---:|---:|
| **Dana Bagi Hasil (DBH)** | 26,73 | 22,27 | 17,64 | 17,09 | `-34,0%` |
| **Dana Alokasi Umum (DAU)** | 601,22 | 598,64 | 497,47 | 495,21 | `-17,3%` |
| **DAK Fisik** | 31,26 | 29,71 | 3,56 | 3,52 | `-88,6%` |
| **DAK Nonfisik** *(BOS, TPG, BOK, BOKB, dll.)* | 136,02 | 135,79 | 136,87 | 130,42 | `+0,6%` |
| **Dana Desa** *(untuk 60 desa)* | 61,54 | 49,47 | 20,14 | 20,00 | `-67,3%` |
| **TOTAL TKDD** | **856,77** | **835,88** | **675,68** | **666,24** | **`-21,1%`** |

### Implikasi Praktis bagi Pengambil Keputusan & Pembinaan Statistik
1. **Ketepatan Sasaran Program Menjadi Mutlak:** Ketika pagu Belanja Modal menyusut dari realisasi `Rp 291,58 M` (`23,05%`) di `2024` menjadi `Rp 83,26 M` (`7,91%`) di `2025` dan pagu `Rp 48,54 M` (`5,12%`) di `2026`, setiap rupiah belanja pembangunan dan Dana Desa (`Rp 20,14 M` di `2026`) tidak lagi boleh tersebar merata tanpa prioritas wilayah berbasis bukti.
2. **Daya Ungkit PAD:** Di tengah penurunan transfer pusat `-21,1%`, realisasi PAD justru menunjukkan tren positif dari `Rp 98,62 M` (`2020`) menjadi `Rp 179,70 M` (`2025`), yang memperkuat relevansi keterkaitan data **BPKAD**, **BPPRD**, **DPMPTSPKUKM** (NIB/investasi), dan sensus usaha **SE2026** (agregat teranonimisasi) untuk perluasan basis ekonomi lokal.
3. **Dukungan Langsung bagi BPKAD (Lokus Emas EPSS 2028):** Arsip terstruktur ini dapat langsung dibandingkan dengan data LRA internal BPKAD (sekaligus memperbaiki temuan skema Bank Oneda pada [`profil-skema-bank-oneda-6-opd-prioritas.md`](profil-skema-bank-oneda-6-opd-prioritas.md)) tanpa menambah beban kompilasi manual staf BPKAD.

---

## 4. Batasan Metodologis (Kejujuran Epistemik)
- Data DJPK SIKD menyajikan angka makro per jenis akun/transfer, **bukan rincian subkegiatan per OPD atau daftar penerima manfaat mikro**. Pengaitan ke subkegiatan APBD memakai katalog publik DSSD (`audit-dssd-sipd-ewalidata-6102.md`) dan validasi lanjutan bersama BPKAD/Bapperida.
- Angka TA `2026` bersifat sementara (realisasi berjalan per 4 Desember 2026) dan tidak boleh diperlakukan setara dengan LRA teraudit BPK tanpa catatan status (`obs_status = "provisional"` di PostgreSQL 16).
