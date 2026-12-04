# REPOSITORI PENGOLAHAN WILKERSTAT SE2026
**BPS KABUPATEN MEMPAWAH (6104)**

Repositori terpusat dan panduan operasional pengolahan spasial Wilayah Kerja Statistik (Wilkerstat) Sensus Ekonomi 2026 untuk lingkungan kerja multi-komputer BPS Kabupaten Mempawah.

---

## 🗺️ 1. Struktur Wilayah & Pembagian Beban Kerja (3 PC IPDS)

Kabupaten Mempawah secara resmi terdiri dari **9 Kecamatan** dan **68 Desa/Kelurahan** dengan total muatan **1.334 SLS/Sub-SLS**. Sesuai regulasi batas maksimal beban kerja **≤ 500 SLS per mitra**, pembagian kerja dikunci berbasis **Kecamatan Utuh (3 Kecamatan per PC)**:

| Komputer | Nama Workstation | Alokasi Wilayah (Kecamatan Utuh) | Rincian SLS per Kecamatan | Total Beban Kerja | Status Regulasi |
| :--- | :--- | :--- | :--- | :---: | :---: |
| **PC 1** | `bps6104-2` *(Drive D:)* | **Mempawah Hilir**, **Mempawah Timur**, **Toho** | Hilir (187), Timur (163), Toho (101) | **451 SLS** | ✅ Aman (< 500) |
| **PC 2** | `bps6104-8` *(Drive C:)* | **Sungai Pinyuh**, **Anjongan**, **Sungai Kunyit** | Pinyuh (210), Anjongan (81), S. Kunyit (139) | **430 SLS** | ✅ Aman (< 500) |
| **PC 3** | `bps` / PC Mitra 3 | **Jongkat**, **Segedong**, **Sadaniang** | Jongkat (236), Segedong (134), Sadaniang (83) | **453 SLS** | ✅ Aman (< 500) |
| **TOTAL** | **Jaringan Mesh 3 PC** | **9 Kecamatan Resmi Kab. Mempawah** | **Pas 3 Kecamatan per Komputer** | **1.334 SLS** | **100% Klop** |

---

## ⚠️ 2. Catatan Kritis: Resolusi Anomali Pengkodean Wilkerstat

Dalam data spasial mentah dan dokumen pengolahan BPS, terdapat sejumlah anomali kode yang wajib dipatuhi:

### A. Daftar 9 Kecamatan Resmi Kabupaten Mempawah
Kabupaten Mempawah **HANYA memiliki 9 Kecamatan**:

| Kode Kec (`kdkec`) | Nama Resmi Kecamatan (`nmkec`) | Catatan Nomenklatur |
| :---: | :--- | :--- |
| **`080`** | **JONGKAT** | Nama resmi baru pengganti **SIANTAN** (PP No. 41/2019) |
| **`081`** | **SEGEDONG** | Pemekaran dari Siantan |
| **`090`** | **SUNGAI PINYUH** | - |
| **`091`** | **ANJONGAN** | Pemekaran dari Sungai Pinyuh |
| **`100`** | **MEMPAWAH HILIR** | Ibukota Kabupaten |
| **`101`** | **MEMPAWAH TIMUR** | Pemekaran dari Mempawah Hilir |
| **`110`** | **SUNGAI KUNYIT** | - |
| **`120`** | **TOHO** | - |
| **`121`** | **SADANIANG** | Pemekaran dari Toho |

### B. Anomali 6 SLS di Desa Sungai Purun Besar (Kecamatan Segedong)
* **Masalah**: Pada data mentah `Final_SLS_202516104.geojson`, terdapat 6 SLS di Desa **Sungai Purun Besar** yang memiliki kode SLS `6104081003...` (kode kecamatan `081` = Segedong), namun pada kolom `nmkec` keliru tertulis `"JONGKAT"`.
* **Daftar 6 SLS Terdampak**:
  1. `61040810031001` - SUNGAI PURUN BESAR (SAWAH)
  2. `61040810030018` - SUNGAI PURUN BESAR (RT 018 RW 07 DUSUN PELITA)
  3. `61040810030019` - SUNGAI PURUN BESAR (RT 019 RW 08 DUSUN PELITA)
  4. `61040810030020` - SUNGAI PURUN BESAR (RT 020 RW 08 DUSUN PELITA)
  5. `61040810030021` - SUNGAI PURUN BESAR (RT 021 RW 08 DUSUN PELITA)
  6. `61040810031002` - SUNGAI PURUN BESAR (KEBUN KELAPA)
* **Resolusi & Panduan Kerja**:
  * Kedua wilayah ini berada di bawah **PC 3**, sehingga tidak terjadi persilangan batas antar-PC.
  * Petugas PC 3 wajib menyinkronkan atribut `nmkec` menjadi **`SEGEDONG`** saat editing atribut di QGIS.
  * Pipeline penggabungan master (`pipeline_penggabungan_master.py`) telah dilengkapi proteksi otomatis untuk menormalkan 6 SLS ini ke Kecamatan Segedong berbasis kode `081`.

---

## 📁 3. Struktur Direktori Repositori

```text
Pelatihan_Wilkerstat/
├── 01_Modul_Pelatihan/                # 11 Modul SOP & Panduan Resmi BPS RI
├── 02_Model_dan_Style_QGIS/           # 9 Processing Models (.model3), Styles (.qml), Templates (.qpt)
├── 03_Master_Layout_Project/          # Proyek Master Layout, Peta Digital, Geopackage Nasional
│   ├── Project_PC1_MempawahHilir_MempawahTimur_Toho.qgz
│   ├── Project_PC2_SungaiPinyuh_Anjongan_SungaiKunyit.qgz
│   └── Project_PC3_Jongkat_Segedong_Sadaniang.qgz
├── 05_Scan_Peta_WSS/                  # Repositori Scan Peta Analog (JPG / PDF)
├── 06_Workspace_3_PC/                 # Folder Partisi Kerja 3 Komputer
│   ├── PC1_MempawahHilir_MempawahTimur_Toho/   (451 SLS)
│   ├── PC2_SungaiPinyuh_Anjongan_SungaiKunyit/ (430 SLS)
│   └── PC3_Jongkat_Segedong_Sadaniang/         (453 SLS)
├── output_final_kabupaten/            # Hasil Penggabungan Master Siap Unggah ke GS
├── pipeline_penggabungan_master.py    # Script Otomasi Validasi, Merge & Dissolve Desa/Kec
├── sync_gdrive_ipds.py                # Script Sinkronisasi GDrive Ban Berjalan (OAuth Infisical)
└── PANDUAN_ALUR_PENGOLAHAN_3_PC.md    # Buku Saku Prosedur Operasional Standar (SOP)
```

---

## 🔄 4. Siklus Pengolahan Harian Petugas (Looping per SLS)

1. **Buka Proyek QGIS**: Buka shortcut di Desktop (`Proyek QGIS PC x`).
2. **Olah Titik Bangunan**: Jalankan model `01 Identifikasi Titik`, `02 Pengecekan Titik`, dan `03 Updating Posisi Titik`. Pastikan titik muatan berada di dalam poligon SLS.
3. **Georeferencing Peta Scan**: Pasang peta scan analog dari folder `scans\` menggunakan plugin *Freehand Raster Georeferencer*.
4. **Editing Batas Poligon**: Aktifkan *Snapping*, gunakan *Split* (pemekaran), *Merge* (penggabungan), atau *Vertex Tool*.
5. **Cek Topologi**: Jalankan panel *Topology Checker* (No Gaps, No Overlap, No Duplicates, No Invalid Geometries) hingga error = 0, lalu jalankan model `25_Fill_Gaps`.
6. **Administrasi Form Kendali**: Buka `Form_Kendali_PCx_....csv` dan tandai status menjadi **Selesai**.

---

## 🏁 5. Eksekusi Penggabungan Master & Unggah GS

Setelah seluruh 3 PC menyelesaikan pengolahan:
1. Jalankan script pipeline penggabungan:
   ```powershell
   python C:\Pelatihan_Wilkerstat\pipeline_penggabungan_master.py
   ```
2. Berkas GeoJSON/GPKG final kabupaten akan terbit di folder `output_final_kabupaten/`:
   * `Final_SLS_6104_Mempawah_SE2026.geojson` (1.334 SLS)
   * `Final_Desa_6104_Mempawah_SE2026.geojson` (67 Desa hasil dissolve otomatis)
   * `Final_Kec_6104_Mempawah_SE2026.geojson` (9 Kecamatan hasil dissolve otomatis)
   * `Final_Titik_Bangunan_6104_Mempawah_SE2026.geojson` (Titik muatan mutakhir)
   * `BERITA_ACARA_VALIDASI_PENGOLAHAN_6104.md`
3. Unggah berkas final ke portal **Geospatial System (GS) BPS RI**.
