# SOP Ingesti Sumber Konteks Multimodal ke `docs/references/`

Sistem ini menerima 5 jenis sumber konteks. Semua sumber mentah harus diubah menjadi Markdown yang terindeks, ringkas, dan dapat diverifikasi oleh manusia maupun coding agent.

---

## 1. Peraturan / Undang-Undang (Teks Digital atau PDF Scanned)
- **Jika teks/PDF digital atau hasil pindai (scanned PDF):**
  1. Simpan file PDF sumber di folder `raw/` lokal (jangan commit file biner besar jika melebihi batas repo; catat nama file & hash di katalog).
  2. Gunakan ekstraktor dokumen berbasis VLM (`agy-doc-extract <file.pdf> -o <dir>`) atau OCR terstruktur untuk menjaga tabel lampiran dan struktur bab/pasal.
  3. Ringkas ke file Markdown di level regulasi yang sesuai (`01-nasional/regulasi/`, `02-provinsi/<kode>/regulasi/`, atau `03-kabupaten-kota/<kode>/regulasi/`), cantumkan nomor pasal kunci dan implikasinya terhadap arsitektur.

## 2. File PDF PPT Pelatihan (Bimtek EPSS, ROMANTIK, INDAH, SDMX, Desa Cantik)
  1. Ekstrak slide & tabel menggunakan `agy-doc-extract` agar diagram alur dan matriks indikator tetap terbaca akurat.
  2. Simpan hasil kurasi di `materi-pelatihan/<tahun>-<penyelenggara>-<topik>.md`.
  3. Tandai bagian mana yang merupakan *aturan baku* vs *tips praktis lapangan*.

## 3. Transkrip Video YouTube (Sosialisasi / Webinar Resmi)
  1. Ambil transkrip/subtitle dari URL YouTube resmi (via utilitas transkrip atau agent-reach read-only).
  2. Bersihkan artefak auto-caption, pertahankan penanda waktu (*timestamp*) untuk klaim penting, dan pisahkan ringkasan konteks pakar dari transkrip mentah.
  3. Simpan di `transkrip-video/<YYYY-MM-DD>-<kanal>-<judul>.md`.

## 4. Riset Web & Live API Probe (oleh Coding Agent)
  1. Verifikasi kebenaran URL, kode status HTTP, nomor regulasi, dan skema API aktual sebelum mencatatnya.
  2. Cantumkan tanggal verifikasi (`YYYY-MM-DD`) dan bedakan fakta teramati vs rencana implementasi.

## 5. Konteks Pakar Statistik & Penyelenggara Lapangan
  1. Tangkap asumsi tersembunyi, anomali pengumpulan data, dan pertanyaan kebijakan prioritas dari pakar BPS maupun operator OPD/desa.
  2. Simpan di `pakar-lapangan/` dan tautkan ke dataset/indikator terkait agar coding agent tidak menarik kesimpulan menyesatkan dari angka mentah.
