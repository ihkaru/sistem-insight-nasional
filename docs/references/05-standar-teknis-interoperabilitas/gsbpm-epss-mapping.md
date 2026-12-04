# Pemetaan GSBPM ke EPSS (Indeks Pembangunan Statistik)

Terakhir diverifikasi: `2026-12-04`

Dokumen ini menjadi jembatan antara **tujuan teknis sistem** (menghasilkan insight actionable) dengan **tujuan pembinaan statistik sektoral 2027** (mengukur dan meningkatkan kualitas proses bisnis statistik OPD).

---

## 1. Kerangka Ukur Resmi: EPSS (Peraturan BPS No. 3 Tahun 2022)

EPSS mengukur tingkat kematangan penyelenggaraan statistik sektoral melalui **Indeks Pembangunan Statistik (IPS)** yang tersusun atas **5 Domain, 19 Aspek, dan 38 Indikator**:

| Domain EPSS | Aspek yang Dinilai | Keterkaitan dengan Sistem Insight Nasional |
|---|---|---|
| **1. Prinsip Satu Data Indonesia (4 Aspek)** | Standar Data Statistik, Metadata Statistik, Interoperabilitas Data, Kode Referensi / Data Induk | Sistem memvalidasi setiap dataset CKAN OPD terhadap SDSN, metadata MS-Keg/Var/Ind, dan kode wilayah Kemendagri/BPS. |
| **2. Kualitas Data (5 Aspek)** | Relevansi, Akurasi, Aktualitas & Ketepatan Waktu, Kemudahan Akses & Kejelasan, Keterbandingan & Koherensi | Insight Engine menampilkan *Data Quality Scorecard* per OPD sehingga celah aktualitas & koherensi langsung terlihat. |
| **3. Proses Bisnis Statistik (4 Aspek)** | Desain Statistik, Pengumpulan/Pengolahan/Analisis, Diseminasi Data, Evaluasi Kegiatan | Mengikuti **8 Fase GSBPM**: *Specify Needs, Design, Build, Collect, Process, Analyze, Disseminate, Evaluate*. |
| **4. Kelembagaan (3 Aspek)** | Komitmen Organisasi, SDM Statistik, Infrastruktur TIK | Pimpinan OPD terdorong berkomitmen ketika melihat dataset mereka menghasilkan insight kebijakan nyata. |
| **5. Statistik Nasional (3 Aspek)** | Keterlibatan Forum Koordinasi Statistik, Pelayanan Permintaan Data, Pembinaan Statistik Sektoral | Mendukung laporan pembinaan Forum Satu Data & koordinasi pembinaan BPS Kab. Mempawah 2027. |

### Skala Maturitas IPS
- `< 1,8`: Kurang
- `1,8 <= IPS < 2,6`: Cukup
- `2,6 <= IPS < 3,5`: Baik
- `3,5 <= IPS < 4,2`: Sangat Baik
- `4,2 <= IPS <= 5,0`: Memuaskan

---

## 2. Lingkaran Umpan Balik Positif (*Virtuous Cycle*) untuk OPD Mempawah

```text
Data OPD di Bank Oneda (CKAN) + Data BPS (WebAPI/SDMX) + Konteks Pakar
        │
        ▼
Coding Agent (dengan guardrails kualitas & validasi)
        │
        ├──► 1. Insight Actionable untuk Kepala Daerah / Kepala OPD
        │       ("OPD melihat data mereka benar-benar dipakai mengambil keputusan")
        │
        └──► 2. Laporan Celah Kualitas & Rekomendasi Perbaikan GSBPM
                ("Data belum terstandar / terlambat / tanpa metadata -> membatasi insight")
                        │
                        ▼
             OPD termotivasi memperbaiki GSBPM, ROMANTIK, & INDAH
                        │
                        ▼
               Kenaikan Skor IPS / EPSS & Kepercayaan Publik
```
