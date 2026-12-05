# Profil & SOP Dasar 4 Desa/Kelurahan Cantik Kabupaten Mempawah

> **Fase Roadmap:** `PH-0013E` (`[AGENT - Cepat]`) | **Diverifikasi:** `2026-12-05`  
> **Sumber Data Terverifikasi:** Crosswalk 10-digit [`master-kode-wilayah-10digit.json`](master-kode-wilayah-10digit.json), agregat Wilkerstat `2026_1` [`6104_muatan.csv`](wilkerstat-2026/6104_muatan.csv), dan [`rekap_landmark_teranonimisasi_subsls_6104.csv`](wilkerstat-2026/rekap_landmark_teranonimisasi_subsls_6104.csv) *(seluruhnya Zona 2 agregat non-PII)*.  
> **Arsip JSON:** [`profil-4-desa-cantik-mempawah.json`](profil-4-desa-cantik-mempawah.json)

---

## 1. Profil Kuantitatif 4 Lokus Desa Cantik (Kecamatan Mempawah Timur `61.02.18` / `6104101`)

| Desa / Kelurahan | Kode Kemendagri | Kode BPS (`geo_id`) | Angkatan | SLS (Berpenghuni) | KK | Titik Bangunan | Usaha (Wilkerstat) | BKU |
|---|---|---|---|---:|---:|---:|---:|---:|
| **Desa Sejegi** | `61.02.18.2004` | `6104101007` (`geo-6104101007`) | Desa Cantik 2025 (Baseline Rintisan) | 19 (18) | 699 | 912 | 450 | 43 |
| **Desa Pasir Palembang** | `61.02.18.2005` | `6104101004` (`geo-6104101004`) | Desa Cantik 2026 (Lokus Prioritas) | 17 (14) | 1.043 | 1.208 | 467 | 37 |
| **Kelurahan Pasir Wan Salim** | `61.02.18.1002` | `6104101001` (`geo-6104101001`) | Desa Cantik 2026 (Lokus Prioritas) | 17 (17) | 947 | 1.245 | 430 | 96 |
| **Desa Sungai Bakau Kecil** | `61.02.18.2007` | `6104101002` (`geo-6104101002`) | Desa Cantik 2026 (Lokus Prioritas) | 38 (37) | 1.623 | 1.969 | 751 | 107 |
| **TOTAL 4 LOKUS** | `61.02.18.*` | `6104101*` | 2025–2026 | **91 (86)** | **4.312** | **5.334** | **2.098** | **283** |

### Konteks Strategis & Fiskal Desa (`P7`)
- **Tunggangan Kegiatan Rutin (`Ride Score = 4`):** Penyusunan **RKP Desa** (Juli), penetapan (**<= 30 September**), dan penyampaian **Daftar Usulan RKP Desa ke Bupati melalui Camat** (**<= 31 Desember**, `Permendesa PDTT 21/2020`).
- **Urgensi Ketepatan Sasaran Dana Desa (`PH-0013D`):** Pagu Dana Desa se-Kabupaten Mempawah pada SIKD DJPK turun **`-67,3%`** dari `Rp 61,54 M` (`2025`) menjadi `Rp 20,14 M` (`2026`, untuk 60 desa). Profil berbasis agregat SLS (`KK`, `usaha`, `BKU`) membantu pemerintah desa memfokuskan usulan RKP Desa pada RT/dusun dengan kepadatan kerentanan dan potensi ekonomi tertinggi.

---

## 2. SOP Ringkas Permintaan & Pemutakhiran Data Desa Cantik (1 Halaman)

1. **Standar Identitas Wilayah (Wajib 10 Digit):** Setiap tabel desa (Monografi, Potensi Desa, usulan RKP Desa) wajib menyertakan `kode_kemendagri_desa` (mis. `61.02.18.2004`) dan `kode_bps_desa` (mis. `6104101007`) agar otomatis tersambung ke `geo_units` PostgreSQL 16 dan peta SLS Wilkerstat.
2. **Pemisahan Zona Privasi (UU No. 27/2022 PDP & UU No. 16/1997):**
   - **Zona 1 (Internal Pemerintah Desa / Verifikasi DTSEN):** Daftar nama/NIK penerima bansos atau keluarga rentan hanya disimpan secara tertutup untuk verifikasi Musdes; **dilarang keras** diunggah ke portal terbuka, WhatsApp grup publik, atau database sentral Zona 2.
   - **Zona 2 (Publikasi Monografi / Ingest `sin`):** Hanya agregat per dusun/RT/SLS (`jumlah_kk`, `jumlah_usaha`, `jumlah_bku`, fasilitas layanan dasar) tanpa nama individu, NIK, atau nomor KK.
3. **Alur 4 Langkah Permintaan & Publikasi Data oleh Agen Statistik Desa:**
   - **Langkah 1 (Permintaan / Pengumpulan):** Catat jenis data, tujuan penggunaan (RKP Desa / Musrenbang / publikasi), dan sumber data pada log metadata sederhana.
   - **Langkah 2 (Pemeriksaan Mutu Awal):** Pastikan 1 baris header datar (tanpa *merged cells*), format angka tanpa tanda `Rp`/titik ribuan di CSV, dan cek total baris cocok dengan jumlah RT/SLS (`17–38` SLS).
   - **Langkah 3 (Persetujuan Kepala Desa/Lurah & Camat):** Verifikasi singkat oleh Sekretaris Desa/Kepala Desa atau Lurah; kirim agregat ke Kecamatan (`kab-6102-walidata-pendukung-kecamatan`) dan Diskominfo/BPS.
   - **Langkah 4 (Ingest Terverifikasi):** Agen/operator Hub BPS–Diskominfo menjalankan `sin ingest file <berkas.csv> --tier desa --collector desa-6102-pemdes --dry-run` sebelum simpan live ke PostgreSQL 16.
