# Profil Skema Aktual Bank Oneda — 6 OPD Prioritas Kabupaten Mempawah

> **Fase Roadmap:** `PH-0013C` (`[AGENT - Cepat]`, P1-Segera)  
> **Tanggal Audit Berkas Aktual:** `2026-12-05`  
> **Cakupan:** **6 OPD prioritas** yang mewakili **273 dari 426 dataset (`64,1%`)** dan **2.697 dari 3.915 berkas (`68,9%`)** di portal Satu Data Kabupaten Mempawah (`https://satudata.mempawahkab.go.id`), diuji melalui unduhan deterministik **40 berkas aktual (`CSV` & `XLSX`)**.  
> **Arsip Profil Mesin (JSON):** [`profil-skema-bank-oneda-6-opd-prioritas.json`](profil-skema-bank-oneda-6-opd-prioritas.json) *(mencakup checksum `SHA-256`, daftar kolom aktual, jumlah baris/kolom, gaya desimal, dan daftar temuan per berkas)*.

---

## 1. Kesimpulan Utama (Kabar Baik & Celah Nyata)

- **Fondasi Templat Walidata Sudah Baik:** Dari seluruh **40 berkas aktual** (campuran `CSV` dan `XLSX`) yang diunduh pada 6 OPD prioritas, ditemukan **`0` sel tergabung (*merged cells*)**, **`0` baris judul bertingkat (*preamble title rows*)**, dan **`0` kolom kebocoran PII** (seperti `NIK`, `no_kk`, atau nama pasien). Mayoritas berkas sudah mengikuti kerangka kolom dasar Satu Data (`kode_provinsi`, `nama_provinsi`, `kode_bps_kabupaten`, `kode_kemendagri_kabupaten`, `nama_kabupaten_kota`, `tahun`, nilai, `satuan`).
- **Tantangan Sebenarnya Ada pada Konsistensi Skema & Kebersihan Mekanis:** Hambatan otomatisasi ingestion lintas-OPD bukan disebabkan oleh tabel Excel yang "hancur total", melainkan oleh **8 pola anomali berulang** (salah ketik header, garis bawah ganda, perbedaan konvensi nama kolom antar-OPD, baris/kolom kosong hantu, awalan `Rp` pada angka CSV, perbedaan pemisah `;` vs `,`, dan jeda keterbaruan tahun data).

---

## 2. Peta Profil 6 OPD Prioritas

| OPD Prioritas | Peran Strategis | Dataset / Berkas | Rentang Tahun | Sampel Diuji | Temuan Skema Aktual Terverifikasi |
|---|---|---:|---|---:|---|
| **BPKAD** | Lokus Emas EPSS 2028 (Fiskal/APBD) | 3 / 19 | `2020–2023` | 6 | Typo **`relisasi`** (6/6 berkas); salah label kolom **`belanja_daerah`** pada berkas Pembiayaan 2022 (2/6); **988 baris kosong hantu** di XLSX Belanja 2022 & 2023 (2/6); baris kosong `;;;;;;;;;` di CSV (6/6); angka berawalan `Rp` + titik ribuan (`Rp154.472.790.336`) dan typo teks *"Pendapatan Darah"*; jeda rilis 2–3 tahun. |
| **DPMPTSPKUKM** | Lokus Emas EPSS 2028 (Investasi/NIB/UMKM) | 25 / 134 | `2019–2025` | 8 | Tabel lebar 14–20 kolom (`wide_table_needs_unpivot`, 4/8) seperti NIB bulanan & koperasi per jenjang binaan; **9 kolom kosong hantu** di kanan CSV `Top-5-Kbli-2023` (`19` slot untuk `10` kolom); pemisah CSV `;` + desimal koma (`4/8`). |
| **Dinkes-PPKB** | Lokus EPSS 2026 & Stunting *(Volume #1)* | 121 / 1.530 | `2019–2025` | 8 | Garis bawah ganda **`nama__kecamatan`** pada 8/8 berkas; **nama kolom sepanjang kalimat (94 karakter)** pada 6/8 berkas (mis. `jumlah_bayi_usia_0_sampai_11_bulan_yang_meninggal_...`); tabel lebar 16–20 kolom (8/8); inkonsistensi `kode_puskesmas` vs `kode_faskes`; CSV koma desimal vs XLSX titik desimal. |
| **Disperindagnaker** | Lokus EPSS 2026, TPT & TPID | 20 / 223 | `2019–2025` | 6 | **Konvensi nama kolom wilayah berbeda sendiri** di 6/6 berkas (`kode_wilayah_kerja_statistik`, `kode_wilayah_administrasi`, `kecamatan`) vs 5 OPD lain (`kode_bps_kabupaten`, `kode_kemendagri_kabupaten`, `nama_kecamatan`); kolom lebar `laki_laki`/`perempuan`/`total` (2/6); pemisah CSV `;`. |
| **Distan KPKP** | Ketahanan Pangan & PDRB Pertanian | 65 / 387 | `2019–2023` | 6 | **Jeda rilis 2 tahun** (terhenti di `2023`, belum ada `2024–2025`; masih menyisakan 9 berkas format lawas `.XLS`); campuran ribuan titik + desimal koma di CSV (`id_dot_thousand_comma_decimal`) vs desimal titik di XLSX; pemisah CSV `;`. |
| **RSUD dr. Rubini** | Layanan Kesehatan Rujukan *(Volume #2)* | 39 / 404 | `2019–2025` | 6 | **Struktur kolom paling bersih dan seragam** (12 kolom standar + `kode_faskes` + `bulan`), **namun pemisah CSV memakai koma `,`** (berbeda dari 5 OPD lain yang memakai `;`) serta kapitalisasi format CKAN bercampur (`csv`/`CSV`, `xlsx`/`XLSX`). |

---

## 3. Matriks Pemetaan Temuan Hulu → GSBPM, EPSS, & Aturan Normalisasi `sin-core`

Setiap temuan di atas langsung melayani **dua sasaran sekaligus (*Sekali Dayung*, `EA-09`)**: memperbaiki keandalan parser `crates/sin-core` sekaligus menjadi umpan balik konkret bagi **SOP Quality Gate Walidata (`40103`)** dan pembinaan OPD 2027.

| Pola Anomali Aktual | Jumlah Temuan (dari 40 Sampel) | Fase GSBPM | Kode EPSS | Penanganan Otomatis di `sin-core` & Umpan Balik Hulu |
|---|---:|---|---|---|
| Pemisah CSV titik-koma `;` vs koma `,` | `17` (`;` pada 5 OPD, `,` pada RSUD) | `5.1 Integrate Data` | `20201` / `40103` | Auto-deteksi delimiter di `sin-core`; standar baku Walidata sebaiknya menetapkan 1 konvensi (`,` RFC 4180) tanpa pemisah ribuan. |
| Tabel melebar (*wide format* 14–20 kolom / gender / bulan) | `14` | `5.1 Integrate Data` | `20501` | Normalizer `sin-core` membaca tiap kolom numerik ke dimensi `JSONB` (atau *unpivot* terstruktur); OPD diarahkan memakai *tidy long format* pada dataset baru. |
| Garis bawah ganda (`nama__kecamatan`) & typo kolom (`relisasi`) | `14` (`8` + `6`) | `5.3 Review and Validate` | `20201` / `40103` | Peta alias header otomatis di `sin-core` (`nama__kecamatan` → `nama_kecamatan`, `relisasi` → `realisasi`) + laporan otomatis ke `validation_checks`. |
| Baris kosong hantu (`;;;;;;;;;` / 988 baris XLSX) & kolom kosong hantu | `11` (`8` + `2` + `1`) | `5.3 Review and Validate` | `20201` / `40103` | Parser membuang baris/kolom kosong sebelum menulis observasi dan mencatat jumlah baris tersaring ke `validation_checks`. |
| Nama kolom kalimat panjang (`> 45` karakter, Dinkes-PPKB) | `6` | `2.2 Design Variable Descriptions` | `20501` | Tetapkan nama variabel pendek berbasis Kamus SDSN di templat Walidata; simpan definisi panjang di metadata, bukan nama kolom CSV. |
| Divergensi nama kolom wilayah (Disperindagnaker vs 5 OPD lain) | `6` | `5.2 Classify and Code` | `20501` | Resolver kolom wilayah `sin-core` mengenali `kode_wilayah_kerja_statistik*` maupun `kode_bps_*`, lalu menyamakannya ke `geo_units` Wilkerstat `2026_1`. |
| Salah label kolom `copy-paste` (Pembiayaan BPKAD berlabel `belanja_daerah`) | `2` | `5.3 Review and Validate` | `20201` / `20502` | Masuk cek konsistensi judul-vs-kolom Walidata (`40103`) dan koreksi cepat saat pendampingan BPKAD. |
| Nilai uang CSV bertanda `Rp` + titik ribuan (BPKAD) & desimal campur | Terdeteksi pada BPKAD & Distan | `5.3 Review and Validate` | `20201` | `parse_indonesian_number` di `sin-core` otomatis membersihkan awalan `Rp`/`IDR` dan menormalisasi format ribuan titik / desimal koma Indonesia. |
| Jeda keterbaruan 2–3 tahun (BPKAD & Distan berhenti di 2023) | 2 dari 6 OPD | `7.2 Produce Dissemination Products` | `20301` / `20302` | Ditutup sementara lewat SIKD DJPK (`PH-0013D`) dan diselesaikan permanen lewat klausul KAK (`20301`) & *Advance Release Calendar* 2027 (`20302`). |

---

## 4. Tindak Lanjut Teknis & Pembinaan
1. **Langsung Terpasang di Mesin (`sin-core`):** Aturan pembersihan `Rp`/titik ribuan, alias header `relisasi` & `nama__kecamatan`, pengenalan kolom `kode_wilayah_kerja_statistik`, serta catatan audit `validation_checks` GSBPM/EPSS langsung ditanamkan di [`crates/sin-core/src/ingest.rs`](../../../../../crates/sin-core/src/ingest.rs).
2. **Langsung Dapat Dipakai Walidata Diskominfo (`40103`):** 8 pola anomali di atas dapat dijadikan 8 aturan pemeriksaan otomatis pertama pada SOP *Quality Gate* Walidata ([`05-draf-sop-quality-gate-walidata-diskominfo.md`](../paket-quick-win-2026/05-draf-sop-quality-gate-walidata-diskominfo.md)) tanpa membebani staf memeriksa berkas satu per satu secara manual.
