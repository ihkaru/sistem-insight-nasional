# Protokol Respons Cepat: Jawaban dalam 12 Jam, 3 Hari, 10 Hari

> **Status:** rancangan kerja `[hipotesis]`, belum pernah diuji. Pengujian pertama adalah latihan simulasi `PH-0041D`. Bentuk bertingkat dan format jawaban bertahap diadaptasi dari program respons cepat bukti kebijakan (McMaster Health Forum) `[sekunder]`. Angka tingkat (12 jam, 3 hari, 10 hari) adalah usulan penyusun, bukan angka dari sumber itu.

Latar belakang: pimpinan daerah kadang bertanya langsung ke BPS ("mengapa indikator X tidak tercapai?", "berapa inflasi bulan ini?") dan jawabannya dibutuhkan dari hafalan atau dalam paparan layar. Lihat [`05-peta-titik-nyeri-dan-arah-nilai.md`](../../../../architecture/05-peta-titik-nyeri-dan-arah-nilai.md).

## 1. Tiga Tingkat Respons

| Tingkat | Waktu | Keluaran | Cocok untuk |
|---|---|---|---|
| **T1 Kilat** | 12 jam | Satu halaman atau 5 slide, deskriptif | Pertanyaan pimpinan, rapat mendadak |
| **T2 Singkat** | 3 hari kerja | Naskah 3 sampai 5 halaman dengan pembanding wilayah dan runtun waktu | Bahan LKPJ/rapat DPRD, penjelasan indikator meleset |
| **T3 Mendalam** | 10 hari kerja | Telaah dengan rancangan analisis (bukan hanya deskripsi) | Evaluasi pengaruh investasi atau intervensi |

Aturan tegas: **T1 tidak pernah memuat klaim sebab.** Klaim sebab hanya boleh keluar dari T3 dengan rancangan kausal yang ditulis di muka (`RISK-07`).

## 2. Struktur Jawaban Standar (Satu Halaman)

Urutan tetap, supaya penjawab tidak perlu berpikir tentang format saat tertekan:

1. **Angkanya**: nilai, periode, satuan, sumber, tanggal rilis.
2. **Terhadap target**: target tahun ini (dari Tabel 3.3 RPJMD), selisih, dan kenaikan per tahun yang dibutuhkan ke 2029/2030.
3. **Seberapa pasti**: label keandalan A/B/C dan, bila tersedia, galat relatif. Pakai kalimat "belum bisa dibedakan dari fluktuasi sampling" bila perubahan kecil. Jangan menulis "tidak ada perubahan".
4. **Apa yang memengaruhi**: dari dosier indikator. Tandai mana fakta dan mana hipotesis.
5. **Yang sudah dilakukan**: intervensi OPD yang terdokumentasi.
6. **Rekomendasi**: 1 sampai 3, masing-masing dengan pemilik tindakan. Keputusan nilai tetap milik pengambil keputusan.
7. **Yang belum diketahui**: tulis eksplisit.

## 3. Lini Waktu T1 (12 Jam)

| Jam | Pekerjaan | Pelaku |
|---|---|---|
| H+0 sampai H+1 | Catat pertanyaan persis, penanya, tenggat, dan tingkat (T1/T2/T3). Buka dosier indikator terkait | HUMAN |
| H+1 sampai H+3 | Tarik angka terbaru dari WebAPI BPS atau berkas arsip. Hitung selisih terhadap target. Susun draf bagian 1 sampai 3 | AGENT |
| H+3 sampai H+5 | Isi bagian 4 dan 5 dari dosier dan konfirmasi dengan OPD pengampu (telepon cukup) | HUMAN |
| H+5 sampai H+7 | Susun satu halaman dan 5 slide. Tandai hipotesis | AGENT |
| H+7 sampai H+9 | Tinjau: apakah ada kalimat yang menyiratkan sebab tanpa bukti? Apakah ada angka tanpa sumber? | HUMAN |
| H+9 sampai H+12 | Kirim dan siapkan dua pertanyaan lanjutan yang paling mungkin | HUMAN |

Jam ini adalah target rancangan. Latihan `PH-0041D` mengukur waktu sebenarnya dan hasilnya dicatat sebagai garis dasar.

## 4. Kerangka 5 Slide

1. Jawaban satu kalimat dan angkanya.
2. Lintasan ke target (grafik runtun waktu dan garis target).
3. Seberapa pasti angkanya.
4. Faktor pengaruh dan apa yang sudah dilakukan.
5. Rekomendasi dan yang belum diketahui.

## 5. Kartu Angka Hafalan

Satu kartu per topik yang sering ditanya. Isinya angka terkini, target tahun ini, dan satu kalimat penjelasan. Kartu diturunkan dari dosier, bukan ditulis tangan terpisah, supaya tidak basi. Kartu dibuat untuk 6 indikator prioritas terlebih dahulu (`PH-0019P`). Topik yang hampir pasti ditanya: inflasi dan harga pangan (TPID), kemiskinan, pengangguran, pertumbuhan ekonomi, IPM, stunting.

## 6. Aturan Kejujuran

- Jangan memberi angka tanpa sumber dan tanggal rilis.
- Jangan menyimpulkan sebab. Tulis "hipotesis" bila ada dugaan.
- Bila tidak tahu, katakan tidak tahu dan sebut kapan bisa dijawab.
- Revisi dinyatakan terbuka: bila angka diperbarui, tulis angka lama, angka baru, dan alasannya.
- Pertanyaan pengaruh investasi: jawab dengan gambaran deskriptif (tren, pembanding) di T1. Rancangan sintetis/DiD, uji plasebo, dan efek limpahan baru dibahas di T3 `[sekunder]`.

## 7. Peran

| Peran | Tanggung jawab |
|---|---|
| Penanggung jawab jawaban (BPS Mempawah) | Memutuskan tingkat, menandatangani jawaban |
| Pengampu data OPD | Memberi konteks program dan intervensi |
| Coding agent | Tarik data, hitung, susun draf, tandai hipotesis |
| Penanya | Memberi tenggat dan tujuan penggunaan |
