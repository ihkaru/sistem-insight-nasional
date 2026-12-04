# Konteks Pakar Statistik & Penyelenggara Lapangan (`pakar-lapangan/`)

> **Prinsip Inti Sistem:**
> `Data Mentah (SDMX + WebAPI BPS + CKAN) + Konteks Pakar Lapangan + Guardrails CALM + Coding Agent -> Insight Actionable Terpercaya`

Data statistik tanpa konteks lapangan sering menghasilkan interpretasi yang keliru (misalnya mengira lonjakan angka pelaporan sebagai lonjakan kasus riil, padahal disebabkan perubahan definisi operasional, pemekaran desa, atau keterlambatan input sistem).

## Kategori Konteks Pakar yang Dikumpulkan di Folder Ini

1. **Konteks Metodologi Statistik (Pakar BPS):**
   - Catatan keterbandingan antar tahun (*break in series*), batas *confidence interval* survei (Susenas, Sakernas, Survei Pertanian), dan *coverage error*.
   - Panduan pembacaan indikator makro (PDRB, kemiskinan, TPT, IPM) agar tidak disalahgunakan untuk analisis level desa apabila rancang sampelnya hanya representatif di level kabupaten.
2. **Konteks Penyelenggara Lapangan Non-BPS (OPD, Puskesmas, Penyuluh, Perangkat Desa):**
   - Perubahan SOP pencatatan administrasi di OPD (misal: migrasi aplikasi pencatatan, perubahan batas wilayah puskesmas/UPTD, program bantuan baru).
   - Catatan keterbatasan cakupan wilayah (desa sulit sinyal, data belum terdigitalisasi).
3. **Konteks Pembinaan Statistik Sektoral 2027:**
   - Hasil diagnosa kesiapan OPD menuju EPSS, hambatan utama pengisian ROMANTIK dan INDAH, serta daftar *quick wins* insight per OPD untuk membuktikan manfaat langsung perbaikan kualitas data bagi OPD tersebut.

## Konvensi File Catatan
- `<YYYY-MM-DD>-<sumber-peran>-<topik>.md`
  - Contoh: `2026-12-10-bps-mempawah-catatan-keterbandingan-susenas.md`
  - Contoh: `2027-01-15-dinkes-mempawah-konteks-pencatatan-stunting-puskesmas.md`
