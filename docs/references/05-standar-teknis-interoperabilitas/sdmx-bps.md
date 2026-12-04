# Standar SDMX (*Statistical Data and Metadata eXchange*) & Integrasi BPS

Terakhir diverifikasi: `2026-12-04`

---

## 1. Peran SDMX dalam Modernisasi Statistik BPS

**SDMX** (ISO 17369) adalah standar internasional untuk pertukaran data dan metadata statistik secara terstruktur dan terotomatisasi. Bagi BPS RI, implementasi SDMX berkaitan langsung dengan:
- Harmonisasi arsitektur informasi statistik modern (**GSBPM**, **GSIM**, **SDMX**).
- Pemenuhan keterbandingan internasional (termasuk aksesi OECD & pelaporan SDGs).
- Pemetaan **Standar Data Statistik Nasional (SDS / Perban BPS No. 10/2023)** dan metadata di **INDAH (`indah.bps.go.id`)** ke struktur SDMX agar pertukaran lintas instansi tidak bergantung pada file Excel yang format kolomnya berubah-ubah.

---

## 2. Komponen Inti SDMX yang Dipakai sebagai Kontrak Data

| Artefak SDMX | Fungsi | Padanan di Ekosistem Indonesia |
|---|---|---|
| **Concept Scheme** | Mendefinisikan konsep dasar (wilayah, waktu, nilai, kategori) | Konsep & Definisi pada **SDSN** / **SIRUSA** |
| **Codelist** | Daftar nilai baku terstruktur (mis. kode wilayah, kode sektor KBLI, jenis kelamin) | Kode Referensi Kemendagri / BPS (`6104`, `61.02`, KBLI) |
| **DSD (*Data Structure Definition*)** | Menentukan dimensi (*dimensions*), atribut (*attributes*), dan ukuran (*measures*) suatu dataset | Struktur tabel dinamis + Metadata Variabel (**MS-Var**) |
| **Dataflow** | Aliran data spesifik yang terikat pada satu DSD (mis. Dataflow PDRB Triwulanan, Dataflow Kemiskinan Kab/Kot) | Indikator / Dataset Sektoral terstandar |
| **SDMX-JSON / SDMX-ML** | Format pertukaran mesin yang konsisten untuk REST API | Format target interoperabilitas selain CKAN & WebAPI BPS |

---

## 3. Strategi Arsitektur: Menjembatani SDMX + CKAN + WebAPI BPS

Pada kondisi **As-Is** di tingkat kabupaten/kota (seperti Kabupaten Mempawah):
- Data BPS tersedia melalui **WebAPI BPS** (JSON proprietary BPS) dan sebagian tabel publikasi, sementara BPS pusat mengembangkan fondasi **SDMX** (DSD, Dataflow, ontologi SDS-INDAH).
- Data OPD tersedia melalui **CKAN compat API (`satudata.mempawahkab.go.id`)** yang mayoritas masih berupa file `XLSX` dan `CSV` dengan skema kolom heterogen.

Oleh karena itu, **To-Be** sistem ini membangun **Canonical SDMX-Aligned Semantic Layer**:
1. Data dari `WebAPI BPS` (`domain=6104`, `6100`, `0000`) dan `CKAN Bank Oneda` dinormalisasi ke skema dimensi standar terinspirasi SDMX (`REF_AREA`, `TIME_PERIOD`, `INDICATOR_ID`, `UNIT_MEASURE`, `OBS_VALUE`, plus `METADATA_PROVENANCE`).
2. Setiap dataset OPD yang berhasil dinormalisasi dan diberi catatan kualitas (*data quality scorecard*) menjadi umpan balik langsung bagi pembinaan statistik sektoral OPD agar di masa depan OPD mampu memenuhi **SDS + Metadata INDAH + Interoperabilitas** secara native.
