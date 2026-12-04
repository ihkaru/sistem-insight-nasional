# Kurasi Materi Pelatihan ROMANTIK Versi 3 (November 2026)

Sumber: 7 modul resmi **Pelatihan Rekomendasi Kegiatan Statistik Tahun 2026** (BPS RI — Direktorat Diseminasi, Pemberdayaan, dan Evaluasi Penyelenggaraan Statistik & Direktorat Metodologi Statistik dan Sains Data, 19–26 November 2026).

- **Arsip PDF Asli:** `raw/romantik-2026/` (`01` s.d. `07`)
- **Ekstraksi Teks Penuh:** `extracted/romantik-2026/` (`01` s.d. `07`)

---

## 1. Daftar 7 Modul & Cakupannya

| No | Modul | Hal. | Inti Materi |
|---|---|---:|---|
| 01 | `01-Pembukaan.pdf` | 9 | Penegasan bahwa pengelolaan rekomendasi (perencanaan) & metadata (penyajian) adalah **satu kesatuan**; data statistik Romantik 2023–2026. |
| 02 | `02-DPEPS-Rekomendasi-Wujud-Pembinaan.pdf` | 14 | Rekomendasi bukan sekadar kewajiban administratif, melainkan wujud nyata pembinaan statistik sektoral; **Kalbar masuk 4 besar provinsi pengajuan terbanyak 2026 (41 masuk)**. |
| 03 | `03-Revisi-Mekanisme-Rekomendasi-Kegiatan-Statistik.pdf` | 34 | Revisi mekanisme layanan: batas pengajuan **30 hari kerja**, auto-reject **90 hari kalender**, tindak lanjut Surat Komitmen + Metadata INDAH + unggah hasil maks **30 hari**. |
| 04 | `04-Identifikasi-Kegiatan-Statistik.pdf` | 23 | Pembedaan kegiatan administrasi vs kegiatan statistik; pembakuan penulisan judul `[Cara pengumpulan data] + [Komponen utama] + [Cakupan wilayah] + [Komponen tambahan]`. |
| 05 | `05-Desain-Survei-Romantik.pdf` | 65 | Metodologi survei lengkap: probability vs nonprobability sampling, kritik rumus Slovin, *design weight / calibration / trimming*, serta ambang kualitas indikator (**RSE**, **MoE**, **DEFF**). |
| 06 | `06-Pemeriksaan-dan-Penyusunan-Rekomendasi.pdf` | 51 | Kaidah pemeriksaan umum (cek duplikasi, konsistensi variabel-tujuan) & pemeriksaan Blok I–VIII; aturan **Kompromin wajib menghasilkan indikator statistik baru** (bukan sekadar kompilasi tabel tanpa indikator). |
| 07 | `07-Aplikasi-Romantik-v3.pdf` | 61 | Panduan antarmuka **Romantik v3** (Landing Page, Ruang Kerja Produsen Data & Walidata + Admin Walidata, serta Romantik Webadmin v3 internal BPS). |

---

## 2. Aturan Bisnis & Mekanisme Terbaru (`Romantik v3`)

1. **Dasar Hukum Lengkap:** `UU No. 16/1997` (Pasal 17), `PP No. 51/1999` (Pasal 26), `Kepka BPS No. 5 Tahun 2000` (SSN Lampiran poin 4.6), `Kepka BPS No. 7 Tahun 2000` (Tata Cara Penyelenggaraan Survei Statistik Sektoral Pasal 2), dan `Perban BPS No. 4 Tahun 2019` (Pasal 8).
2. **Tiga Cara Pengumpulan Data di Romantik v3:**
   - **Pendataan Lengkap** *(istilah sensus hanya dipakai BPS; instansi lain gunakan "Pendataan"/"Pencacahan")*
   - **Survei** *(Blok V Desain Sampel wajib diisi)*
   - **Kompilasi Produk Administrasi (Kompromin)** *(wajib menghasilkan indikator statistik baru: jumlah, rata-rata, persentase, rasio, proporsi)*
3. **Alur & SLA Layanan:**
   - **Pengajuan:** Produsen Data mengisi & mengirim -> **Walidata wajib menelaah dan menyetujui** sebelum masuk antrean pemeriksaan BPS -> paling lambat **30 hari kerja** sebelum pengumpulan data.
   - **Pemeriksaan & Perbaikan:** Petugas Layanan + Tim Pemeriksa BPS merumuskan catatan pemeriksaan. Jika Produsen Data tidak menindaklanjuti dalam **90 hari kalender**, pengajuan **otomatis DITOLAK**.
   - **Pengesahan & Penerbitan:** Supervisor menyetujui catatan rekomendasi -> Pejabat Penandatangan menerbitkan Surat Rekomendasi (status akhir: *Rekomendasi terbit* / *Ditolak* / *Dibatalkan*).
4. **4 Tindak Lanjut Wajib Pasca-Rekomendasi:**
   - Cantumkan identitas rekomendasi pada instrumen pengumpulan data dan jalankan sesuai rekomendasi.
   - Buat dan unggah **Surat Komitmen**.
   - Laporkan metadata (**MS-Keg**, **MS-Var**, **MS-Ind**) di **INDAH (`indah.bps.go.id`)** — pengisian identitas rekomendasi otomatis mengisi bagian **MS-Keg**.
   - Unggah hasil kegiatan (**1 file PDF maks 10 MB**, atau screenshot dashboard + link) paling lambat **30 hari** setelah tanggal penyajian.
5. **Cakupan Instansi Vertikal vs Pemda:**
   - **Pemda (OPD):** Walidata adalah Diskominfo; Pembina Data adalah BPS sesuai kewenangan wilayah.
   - **Instansi Vertikal di Daerah (mis. Pengadilan Negeri, Kemenag, dll.):** Walidata mengikuti **induk K/L pusat**, sedangkan Pembina Data tetap **BPS di wilayahnya**!

---

## 3. Guardrails Metodologi Statistik untuk Coding Agent (dari Modul 05 & 06)

Aturan wajib berikut harus ditanamkan pada modul `statistical-guardrails` ketika Coding Agent menganalisis data survei atau kompromin:

1. **Larangan Generalisasi Nonprobability Sampling:**
   - Survei dengan *nonprobability sampling* **tidak boleh** digunakan untuk pendugaan parameter populasi maupun analisis inferensia; hanya boleh disajikan sebagai *profiling/deskriptif* unit sampel yang berpartisipasi.
2. **Batas Granularitas Wilayah & *Rare Case*:**
   - Survei dengan ukuran sampel terbatas (dirancang untuk level kabupaten/nasional) **tidak boleh** didisagregasi ke level desa/kelurahan atau variabel berproporsi sangat kecil (*rare case*), karena *sampling error* membengkak.
3. **Ambang Kelayakan Indikator Berbasis RSE (*Relative Standard Error*):**
   - `RSE = (SE / estimasi) x 100%` (pada selang kepercayaan 95%, `RSE ≈ MoE relatif / 1,96`; perhitungkan *Design Effect* `deff`).
   - Acuan standar kelayakan yang dicontohkan dalam modul:
     - **ABS:** `< 25%` andal, `25–50%` gunakan dengan hati-hati, `> 50%` terlalu tidak andal.
     - **Statistics Canada:** `< 16,6%` andal umum, `16,6–33,3%` disertai peringatan, `> 33,3%` tidak andal.
     - **Catatan Khusus:** RSE **tidak berguna** untuk estimasi yang bisa bernilai nol atau negatif (mis. perubahan antarwaktu), dan tidak mengukur *nonsampling error* / bias.
4. **Kompromin Wajib Bernilai Tambah:**
   - Kompilasi Produk Administrasi dalam kegiatan statistik bukan sekadar menumpuk catatan administrasi mentah, melainkan menghasilkan indikator terukur baru disertai proses GSBPM lengkap.
