# Profil Lokus EPSS & Konteks Bukti Dukung OPD Kab. Mempawah (2026)

> **Sumber Kurasi:** Dikurasi secara portabel dari arsip evaluasi EPSS & Pembinaan Statistik Sektoral BPS Kab. Mempawah 2026 (Dinas Kesehatan/DinkesPPKB, Disperindagnaker, Diskominfo, Bapperida) serta Perda Kab. Mempawah No. 3 Tahun 2025 tentang RPJMD 2025–2029.

Dokumen ini menjadi referensi konteks pakar bagi *Coding Agent* mengenai **bagaimana bukti dukung proses bisnis statistik di OPD Kabupaten Mempawah bekerja di lapangan**, termasuk akar masalah kegagalan 10 indikator pada tahap awal EPSS 2026 serta praktik perbaikan yang tervalidasi.

---

## 1. Dua OPD Lokus Sampel EPSS 2026 & Rincian Bukti Proses Bisnisnya

### A. Dinas Kesehatan, Pengendalian Penduduk dan Keluarga Berencana (`DinkesPPKB`)
- **Kegiatan Statistik Sampel:** Penyusunan Profil Kesehatan Kabupaten Mempawah.
- **Keterhubungan Sistem Nasional:** Terdaftar pada **ROMANTIK BPS** (`K-24.6104.002`, target penyajian s.d. 01 April 2025 vs rilis Buku Profil Kesehatan April 2025) dan **INDAH BPS** (MS-Kegiatan berstatus disetujui/diverifikasi BPS Kab. Mempawah).
- **Standar Konsep & Validasi Lapangan (Konteks Analitik):**
  - Kepatuhan konsep indikator rumah sakit (**BOR**, **BTO**) mengacu **Permenkes 1171/2011** untuk keterbandingan antarwaktu `2020–2024` (Indikator `20501`).
  - **Uji Konsistensi Internal (`20502`):** Korelasi logis runtun waktu `2020–2024` antara kunjungan ibu hamil **K1/K4** (invarian logis $K4 \le K1$) terhadap **Kematian Ibu**; ketiadaan narasi uji konsistensi sebelumnya membuat indikator jatuh ke skor 1.
  - **Validasi Akurasi (`20201`):** SOP verifikasi berjenjang Puskesmas–Dinkes + aturan validasi rumus Excel.

### B. Dinas Perindustrian, Perdagangan dan Tenaga Kerja (`Disperindagnaker`)
- **Kegiatan Statistik Sampel:** Pendataan Tenaga Kerja / Pencari Kerja.
- **Keterhubungan Sistem Nasional:** Terdaftar pada **ROMANTIK BPS** (`K-24.6104.005`, target penyajian 01–31 Jan 2025) dan **INDAH BPS** (MS-Kegiatan berstatus **Status 7 Disetujui** oleh BPS Mempawah sejak 14 Nov 2024).
- **Standar Konsep & Validasi Lapangan (Konteks Analitik):**
  - Verifikasi kartu pencari kerja (**AK-1**), *ground check* ke perusahaan mitra industri, dan pembersihan anomali/duplikasi (`20201`).
  - Kepatuhan klasifikasi **KBLI** (usaha) dan **KBJI** (jabatan) serta pembandingan lintas wilayah Mempawah vs Kalbar vs Nasional merujuk **Perda RPJMD Mempawah No. 3 Tahun 2025** (`20501`).
  - **Uji Konsistensi Internal (`20502`):** Rasio pemenuhan **Lowongan Kerja vs Penempatan Tenaga Kerja** (`2020–2024`, rasio 87–93%).

---

## 2. Peran Diskominfo (Walidata), Bapperida, & Rencana Aksi SDI

- **Pemeriksaan Mutu Walidata (`40103`):** Sebelumnya tidak ada dokumen ringkas hasil pemeriksaan mutu di folder evaluasi meski Diskominfo memverifikasi dataset; diperbaiki dengan *Checklist* 5 kriteria kelayakan data oleh Walidata.
- **Forum SDI & Perencanaan Statistik (`40302`, `50301`):**
  - Landasan kelembagaan merujuk pada **SK Bupati No. 391/2019** dan **Draft Rencana Aksi Satu Data Indonesia Kabupaten Mempawah 2024–2026** (matriks 6 program kerja statistik sektoral) serta Notulensi & Daftar Hadir Forum SDI 11 Desember 2024.
  - **Pelajaran Risiko Organisasi:** Surat alasan efisiensi anggaran (*Inpres 1/2025*) yang diunggah menggantikan bukti rapat Forum SDI pernah membuat nilai terkunci — bukti pelaksanaan Forum dan dokumen Rencana Aksi yang sah wajib tersimpan terstruktur.

---

## 3. Implikasi Langsung untuk Desain *Coding Agent* & Arsitektur *To-Be*

1. **Automated EPSS & GSBPM Traceability:** Setiap kali *Coding Agent* mengolah dataset OPD (CKAN `Bank Oneda` + konteks pakar), keluaran analitiknya harus sekaligus menghasilkan artefak yang sah secara struktur untuk indikator **`20501`** (*penjelasan kepatuhan konsep/klasifikasi baku KBLI/KBJI/Permenkes*), **`20502`** (*uji konsistensi logis antarvariabel*), dan **`30302`** (*narasi analisis deskriptif + rekomendasi kebijakan, bukan sekadar tabel angka mentah*).
2. **Pemantauan Ketepatan Waktu (`20302`):** Sistem *To-Be* perlu membandingkan jadwal target tahap diseminasi di **ROMANTIK** (bukan hanya rentang KAK) terhadap tanggal publikasi faktual di **Bank Oneda** / portal OPD.
