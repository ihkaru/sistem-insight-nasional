# Katalog Induk Sumber Konteks (`context-source-catalog.md`)

Terakhir diverifikasi: `2026-12-04`

Dokumen ini memetakan seluruh sumber konteks (regulasi PDF resmi, teks terkurasi, materi pelatihan, audit API, dan catatan pakar lapangan) beserta tautan unduhan resmi apabila ada dokumen yang masih perlu diunduh manual.

---

## 1. PDF Regulasi Resmi yang Sudah Terunduh & Diekstrak di Repo

### A. Tingkat Nasional (`01-nasional/regulasi/raw/` & `extracted/`)
| Berkas PDF Lokal | Sumber Resmi | Ukuran | Status Ekstraksi |
|---|---|---:|---|
| `UU-16-1997-Statistik.pdf` | `peraturan.bpk.go.id/Details/45944` | 79 KB | Terunduh & diekstrak |
| `PP-51-1999-Penyelenggaraan-Statistik.pdf` | `peraturan.bpk.go.id/Details/54353` | 88 KB | Terunduh & diekstrak |
| `UU-6-2014-Desa.pdf` | `peraturan.bpk.go.id/Download/27840` | 539 KB | Terunduh & diekstrak |
| `Perpres-39-2019-Satu-Data-Indonesia.pdf` | `peraturan.bpk.go.id/Details/108813` | 1,6 MB | Terunduh & diekstrak |
| `Permen-PPN-16-2020-Manajemen-Data-SPBE.pdf` | `peraturan.bpk.go.id/Details/192834` | 101 KB | Terunduh & diekstrak |
| `Permen-PPN-17-2020-Portal-SDI.pdf` | `peraturan.bpk.go.id/Details/254838` | 270 KB | Terunduh & diekstrak |
| `Permen-PPN-18-2020-Tata-Kerja-SDI.pdf` | `peraturan.bpk.go.id/Details/254843` | 768 KB | Terunduh & diekstrak |
| `Permendagri-5-2024-SDPDN.pdf` | `peraturan.bpk.go.id/Details/300009` | 608 KB | Terunduh & diekstrak |
| `Permendagri-70-2019-SIPD.pdf` | `peraturan.bpk.go.id/Details/139366` | 146 KB | Terunduh & diekstrak |
| `UU-14-2008-KIP.pdf` | `peraturan.bpk.go.id/Details/38070` | 522 KB | Terunduh & diekstrak |
| `UU-27-2022-PDP.pdf` | `peraturan.bpk.go.id/Details/229219` | 6,5 MB | Terunduh & diekstrak |
| `Perpres-95-2018-SPBE.pdf` | `peraturan.bpk.go.id/Details/96913` | 4,9 MB | Terunduh & diekstrak |
| `Perpres-132-2022-Arsitektur-SPBE.pdf` | `peraturan.bpk.go.id/Details/234778` | 7,7 MB | Terunduh & diekstrak |
| `Perpres-82-2023-GovTech-Layanan-Digital.pdf` | `peraturan.bpk.go.id/Details/273981` | 1,0 MB | Terunduh & diekstrak |
| `Inpres-4-2025-DTSEN.pdf` | `peraturan.bpk.go.id/Details/314649` | 421 KB | Terunduh & diekstrak |
| `Perban-BPS-4-2019-NSPK-Statistik-Sektoral-Pemda.pdf` | `peraturan.bpk.go.id/Details/171676` | 1,4 MB | Terunduh & diekstrak |
| `Perban-BPS-4-2020-Juknis-Standar-Data-Statistik.pdf` | `peraturan.go.id/id/perka-bps-no-4-tahun-2020` | 630 KB | Terunduh & diekstrak |
| `Perban-BPS-3-2022-EPSS.pdf` | `peraturan.go.id/id/perka-bps-no-3-tahun-2022` | 3,3 MB | Terunduh & diekstrak |
| `Perban-BPS-10-2023-Standar-Data-Statistik.pdf` | `peraturan.go.id/id/peraturan-bps-no-10-tahun-2023` | 105 KB | Terunduh & diekstrak |

### B. Tingkat Kabupaten Mempawah (`03-kabupaten-kota/61.02-mempawah/regulasi/raw/` & `extracted/`)
| Berkas PDF Lokal | Sumber Resmi | Ukuran | Status Ekstraksi |
|---|---|---:|---|
| `Perbup-Mempawah-70-2020-Penyelenggara-SDI.pdf` | `peraturan.bpk.go.id/Details/245905` | 3,5 MB | Terunduh & diekstrak ke Markdown/TXT (Pasal 1–12) |
| `Perbup-Mempawah-71-2020-Tata-Kelola-SDI.pdf` | `peraturan.bpk.go.id/Details/245906` | 4,5 MB | Terunduh & diekstrak ke Markdown/TXT (Pasal 1–19) |

---

## 2. Kurasi Materi Pelatihan, Audit API, & Konteks Lapangan

| ID | Jenis | Ringkasan Konten | Lokasi File |
|---|---|---|---|
| `TRN-NAT-01` | Materi Pelatihan (11 Modul PSS 2026) | Kurasi 7 substansi inti BPS RI + Kepka BPS 996/2025 + formula TPSS & Portal SPESIAL | [`01-nasional/materi-pelatihan/2026-bps-ri-pss-kurasi-11-modul.md`](../01-nasional/materi-pelatihan/2026-bps-ri-pss-kurasi-11-modul.md) |
| `TRN-NAT-02` | Materi Pelatihan (7 PDF ROMANTIK v3 2026) | 7 PDF asli + teks ekstrak lengkap (`raw/romantik-2026/` & `extracted/romantik-2026/`) + kurasi aturan Romantik v3 & guardrails RSE/DEFF | [`01-nasional/materi-pelatihan/2026-bps-romantik-v3-kurasi.md`](../01-nasional/materi-pelatihan/2026-bps-romantik-v3-kurasi.md) |
| `ECO-NAT-01` | Peta Ekosistem Platform SDI & SPBE | WebAPI BPS, INDAH, ROMANTIK v3, SPESIAL, SIMBATIK, DTSEN, SIPD-RI e-Walidata (DSSD), JIGN BIG, SIKD Kemenkeu, Prodeskel & SDGs Desa | [`05-standar-teknis-interoperabilitas/ekosistem-platform-sdi-nasional.md`](../05-standar-teknis-interoperabilitas/ekosistem-platform-sdi-nasional.md) |
| `ARC-01` | Prinsip EA & Register Risiko | 8 Prinsip Arsitektur Enterprise (`EA-01`–`EA-08`) & 12 Risiko Tingkat Tinggi (`RISK-01`–`RISK-12`) | [`../../architecture/01-enterprise-architecture-principles.md`](../../architecture/01-enterprise-architecture-principles.md) |
| `AUD-KAB-01` | Audit Penuh CKAN Mempawah | Audit 426 dataset & 3.915 resource di 23 OPD `satudata.mempawahkab.go.id` | [`03-kabupaten-kota/61.02-mempawah/opd-dinas/audit-ckan-mempawah-2026-12-04.json`](../03-kabupaten-kota/61.02-mempawah/opd-dinas/audit-ckan-mempawah-2026-12-04.json) |
| `EXP-KAB-01` | Konteks EPSS 2026 & Strategi 2028 | IPS Mempawah 2,558, 10 indikator nilai 1, SK TPI `500.14.1/133/DISKOMINFO/2026`, 2 Lokus Emas (BPKAD & DPMPTSPKUKM) | [`03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md`](../03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md) |

---

## 3. Tautan Unduhan Manual untuk Dokumen yang Belum Dapat Diunduh Otomatis

| Dokumen yang Belum Terunduh | Alasan Teknis | Tautan Resmi untuk Diunduh Manual oleh Operator (`[HUMAN]`) |
|---|---|---|
| **Peraturan BPS No. 5 Tahun 2020** (Petunjuk Teknis Metadata Statistik) | Portal JDIH BPS mengembalikan halaman HTML / 404 pada jalur file langsung | Cari di `https://jdih.bps.go.id/` (kata kunci: `Nomor 5 Tahun 2020`) atau `https://peraturan.go.id/` |
| **Kepka BPS No. 996 Tahun 2025** (Juknis Pembinaan Statistik Sektoral) & **Kepka BPS No. 846 Tahun 2024** (SDSN) | Keputusan Kepala BPS umumnya diindeks di portal internal/JDIH BPS atau Google Drive pembinaan | Cek `https://jdih.bps.go.id/` atau repositori internal pembinaan (`shared_data/pembinaan_statistik_sektoral_2026/`) |
| **Materi EPSS 2026 & Template LK Analisis Pusat** | Tautan pendek BPS & Google Drive/Slides memerlukan sesi browser/akun Google | `http://s.bps.go.id/MateriEPSS_2026` dan `https://s.bps.go.id/LK-AnalisisHasilEPSS2026` |
| **Produk Hukum Daerah Terbaru di JDIH Mempawah** (SK Bupati TPI EPSS `500.14.1/133/DISKOMINFO/2026`, SK Forum SDI, SK Daftar Data Prioritas) | Rute HTML `jdih.mempawahkab.go.id` memakai tantangan browser WAF `aaPanel` | Unduh via browser di `https://jdih.mempawahkab.go.id/` atau arsip Bagian Hukum Setda / Diskominfo |
| **PDF Asli 11 Slide Pelatihan PSS 2026** *(teks ekstrak sudah tersedia)* | Disimpan di `shared_data/pembinaan_statistik_sektoral_2026/` pada drive bersama | GDrive internal pembinaan BPS / `shared_data/pembinaan_statistik_sektoral_2026/` |
| **Transkrip Video YouTube Sosialisasi BPS / SDI / SDMX** | Membutuhkan daftar URL video pilihan kurator | Tambahkan tautan ke `01-nasional/transkrip-video/` |
