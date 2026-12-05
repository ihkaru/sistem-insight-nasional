# DRAF SOP *QUALITY GATE* PEMERIKSAAN MUTU DATA WALIDATA DAERAH (DISKOMINFO)

> **Status Dokumen:** `[DRAF SIAP KOREKSI — INDIKATOR EPSS 40103]`  
> **Pijakan Empiris:** Memformalkan praktik *Lembar Verifikasi dan Penjaminan Mutu Data* yang sudah berjalan di Diskominfo Kabupaten Mempawah (`Checklist-Mutu-Data-Walidata-Diskominfo`, 5 prinsip kualitas) menjadi SOP resmi yang didukung pemeriksaan otomatis tanpa menambah beban manual operator.

---

## 1. Identitas SOP
- **Unit Pelaksana:** Bidang Pengelola Walidata Daerah, Dinas Komunikasi dan Informatika Kabupaten Mempawah
- **Dasar Hukum:**
  1. Peraturan Presiden Nomor 39 Tahun 2019 tentang Satu Data Indonesia (Pasal 15 tentang Tugas Walidata);
  2. Undang-Undang Nomor 27 Tahun 2022 tentang Pelindungan Data Pribadi;
  3. Peraturan Bupati Mempawah Nomor 70 Tahun 2020 tentang Penyelenggara Satu Data Indonesia;
  4. Peraturan Bupati Mempawah Nomor 71 Tahun 2020 tentang Tata Kelola Satu Data Indonesia (Pasal 10 tentang Verifikasi Mutu Data).
- **Ruang Lingkup:** Seluruh dataset statistik sektoral dari 23 OPD (Produsen Data) dan 9 Kecamatan (Walidata Pendukung) sebelum dipublikasikan pada Portal Satu Data Daerah (**Bank Oneda**, `satudata.mempawahkab.go.id`) maupun disinkronkan ke **SIPD e-Walidata**.

---

## 2. Alur Pemeriksaan Mutu (*Quality Gate* 4 Langkah)

| Langkah | Pelaksana | Aktivitas Utama | Keluaran / Bukti | Batas Waktu |
|---:|---|---|---|---|
| **1. Pengajuan Data** | Produsen Data (OPD) | Mengunggah berkas tabular terbuka (`.csv`/`.xlsx`) + metadata singkat sesuai jadwal ARC ke Bank Oneda (status *Draft*). | Berkas mentah terekam beserta tanggal unggah | Mengikuti ARC OPD |
| **2. Pra-Cek Otomatis (*Hub*)** | Prakom / Statistisi Diskominfo bersama BPS | Menjalankan pemeriksaan teknis otomatis (`sin ingest file --dry-run` & `sin quality`) untuk mengecek: (a) nol data pribadi BNBA/PII, (b) keutuhan kolom/header tanpa salah ketik, (c) format angka konsisten, (d) kecocokan kode wilayah 10-digit (`67` desa / `9` kec). | Log pemeriksaan otomatis (`validation_checks` + *checksum* `SHA-256`) | `<= 1` hari kerja |
| **3. Verifikasi 5 Kriteria Walidata** | Tim Verifikasi Walidata (Diskominfo) | Mengisi **Lembar Verifikasi 5 Kriteria Kualitas** (bagian 3 di bawah). Jika terdapat ketidaklengkapan substansi konsep/metodologi, meminta klarifikasi teknis ke Pembina Data (BPS Mempawah). | Lembar Verifikasi Mutu (`MEMENUHI` / `PERLU PERBAIKAN`) | `<= 3` hari kerja |
| **4. Publikasi / Pengembalian** | Kepala Bidang Pengelola Walidata | Jika `MEMENUHI`: menerbitkan dataset ke status *Publik* di Bank Oneda dan mengarsipkan Lembar Verifikasi sebagai bukti EPSS `40103`. Jika `PERLU PERBAIKAN`: mengembalikan berkas ke OPD disertai catatan koreksi spesifik (maks. 1 halaman). | Dataset publik terverifikasi + arsip lembar mutu | `<= 1` hari kerja |

---

## 3. Lembar Periksa 5 Kriteria Mutu Walidata (Selaras Arsip Diskominfo 2024)

| No | Prinsip Kualitas | Parameter Uji Wajib | Cek Otomatis (`sin`) | Status (`MEMENUHI` / `PERBAIKAN`) | Catatan Evaluasi |
|---:|---|---|---|---|---|
| 1 | **Standar Data** | Kesesuaian konsep, definisi operasional, satuan, ukuran, dan klasifikasi baku (SDSN / KBLI / KBJI / rekening APBD). | Cek keberadaan satuan & indikator | `[ ]` | `[Isi catatan]` |
| 2 | **Metadata Statistik** | Kelengkapan metadata kegiatan, variabel, indikator (MS-Keg/Var/Ind di INDAH), periode referensi, dan status angka. | Cek periode, pengumpul data, & status | `[ ]` | `[Isi catatan]` |
| 3 | **Interoperabilitas** | Format terbuka terbaca mesin (`.csv`/`.xlsx` bersih tanpa *merged header* rusak) dan bebas kolom data pribadi terlarang (`UU PDP`). | Cek parser & blokir PII/BNBA otomatis | `[ ]` | `[Isi catatan]` |
| 4 | **Kode Referensi** | Kesesuaian kode dan penamaan 9 kecamatan & 67 desa/kelurahan dengan Master Kode Wilayah Kemendagri (`61.02`) / BPS (`6104`). | Cek kecocokan crosswalk 10-digit | `[ ]` | `[Isi catatan]` |
| 5 | **Akurasi & Validitas** | Tidak ada duplikasi baris, salah ketik nama kolom (mis. `Relisasi` vs `Realisasi`), desimal campur, atau ketidakkonsistenan penjumlahan/total. | Cek konsistensi numerik & anomali | `[ ]` | `[Isi catatan]` |

---

## 4. Keputusan Walidata & Pengarsipan Bukti
- **Keputusan:** `[ ] DISETUJUI PUBLIKASI` / `[ ] DIKEMBALIKAN UNTUK PERBAIKAN (batas revisi 5 hari kerja)`
- **Nomor Register Verifikasi:** `[500.12.8 / ... / DISKOMINFO / 2026-2027]`
- **Penanggung Jawab Pengesahan:** Kepala Bidang Pengelola Walidata Daerah, Dinas Komunikasi dan Informatika Kabupaten Mempawah.

*Catatan Review Manusia (`<= 20` menit): cocokkan nomor register surat dan nomenklatur bidang terkini di Diskominfo, lalu sahkan sebagai SOP tetap Walidata Daerah sebelum penutupan tahun bukti dukung 2026.*
