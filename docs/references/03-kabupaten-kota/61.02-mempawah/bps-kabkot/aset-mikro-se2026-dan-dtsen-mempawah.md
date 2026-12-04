# Aset Data Mikro SE2026, DTSEN, & Kerangka Spasial Wilkerstat Kab. Mempawah (`6104`)

Dokumen ini memetakan kepemilikan data mikro, batas zona privasi, dan mekanisme aktivasi **intervensi mikro berbasis bukti** di **BPS Kabupaten Mempawah (`6104`)** yang menghubungkan indikator makro RPJMD/OPD langsung ke unit wilayah terkecil (**Kecamatan -> Desa/Kelurahan -> SLS/Sub-SLS -> Klaster Usaha / Kelompok Rentan**).

---

## 1. Aset yang Dipegang BPS Kabupaten Mempawah

| Sumber Aset | Resolusi & Cakupan Mempawah (`6104`) | Lokasi / Status Akses | Peran dalam Intervensi Mikro |
|---|---|---|---|
| **Kerangka Spasial Wilkerstat `2026_1`** *(Final & Di-approve Provinsi)* | **`1.333` SLS/Sub-SLS**, **`67` Desa/Kelurahan**, **`9` Kecamatan** (`0` overlap/gap, sinkron *1-to-1* dengan `6104_muatan.csv`) | Terarsip bebas-PII di [`wilkerstat-2026/`](../../../04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/catatan-anomali-wilkerstat-6104.md) | Peta dasar & kunci *spatial join* (`idsubsls` 16 digit & `iddesa` 10 digit) bagi seluruh data mikro dan sektoral OPD. |
| **Rekap Muatan & Landmark Teranonimisasi** | **`90.915` titik bangunan** (`flag_repair = 0`), **`73.640` KK**, `73.637` BTT, `8.357` BTTK, `5.738` BKU, `3.183` BBTT Non-Usaha, **`40.363` usaha** | Terarsip agregat per Sub-SLS di [`6104_muatan.csv`](../../../04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv) & [`rekap_landmark_teranonimisasi_subsls_6104.csv`](../../../04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/rekap_landmark_teranonimisasi_subsls_6104.csv) | Menandai konsentrasi fisik rumah tangga, rumah kosong (`BTTK`), bangunan usaha khusus (`BKU`), dan kepadatan ekonomi per SLS/Desa. |
| **Data Mikro Sensus Ekonomi 2026 (`SE2026`)** | Level Kabupaten Mempawah (`se2026_nested` 275 kol, `root_table` 311 kol — KBLI, NIB, halal/BPOM, omzet, biaya, aset, digitalisasi, TK) | **Dipegang internal BPS Kab. Mempawah** (IPAS / SQL Lab ber-NDA; dilindungi UU 16/1997 & UU 27/2022 PDP) | Menghitung gap formalitas NIB, potensi sertifikasi halal/BPOM, serapan tenaga kerja, adopsi digital, dan klaster KBLI unggulan per desa/kecamatan. |
| **Data Tunggal Sosial dan Ekonomi Nasional (`DTSEN` — Inpres 4/2025)** | Data terintegrasi individu & keluarga (`nested_dtsen`, `nested_dtsen_var` — ijazah, status kerja, pendapatan, hunian/air minum) | **Akses terotorisasi internal BPS / Pemda sesuai regulasi DTSEN** (zona mikro terproteksi UU PDP) | Penajaman lokus kemiskinan ekstrem, pengangguran terbuka (`TPT`), dan keluarga rentan *stunting*/RTLH. |

---

## 2. Arsitektur Zona Privasi (*Privacy-Preserving Micro-Intervention*)

Agar intervensi mikro tetap tajam hingga tingkat **desa/SLS/klaster usaha** tanpa melanggar **NDA FASIH-DATA**, **UU No. 16 Tahun 1997**, dan **UU No. 27 Tahun 2022 (UU PDP)**:

1. **Zona 1 — Enklave Mikrodata Internal BPS (*Restricted Zone*):**
   - Kueri mentah `SE2026` dan `DTSEN` dijalankan **hanya di lingkungan komputasi internal BPS** yang terotorisasi.
   - Repositori Git ini dan LLM eksternal **tidak pernah menerima berkas BNBA** (`nama_usaha_bang`, `nama_kk`, `nik`, alamat rinci, atau koordinat rumah/usaha individu).
2. **Zona 2 — Agregat Spasial & Segmen Teranonimisasi (*Insight Engine Zone*):**
   - Data mikro dikelompokkan per `idsubsls` / `iddesa` / `idkec` serta klaster sektor (`KBLI` 2–5 digit, status NIB, status halal/BPOM, strata kesejahteraan), disertai ambang proteksi sel kecil (*disclosure avoidance*: hindari sel tunggal yang memungkinkan re-identifikasi) dan pengecekan `RSE`/cakupan.
3. **Zona 3 — Paket Aksi Lintas OPD (*Actionable Delivery*):**
   - **Makro -> Mikro:** Indikator RPJMD/WebAPI (mis. TPT `6,57% -> 6,16%`, Investasi, Stunting `18,8% -> 14,0%`, Kemiskinan) dipasangkan dengan hotspot `Sub-SLS`/`Desa` dari agregat `SE2026` & `DTSEN`, menghasilkan **rekomendasi program terarah ke OPD** (contoh: desa prioritas klinik NIB `DPMPTSPKUKM`, sentra pendampingan halal/BPOM `Disperindagnaker`, desa sasaran pelatihan kerja).
   - **Umpan Balik Epistemic/EPSS:** Setiap paket intervensi menyertakan metadata standar SDSN (`sds/*.json`) dan bukti GSBPM/EPSS sehingga kualitas statistik sektoral OPD ikut naik.

Rujukan teknis struktur tabel: [`skema-mikro-se2026-dan-dtsen.md`](../../../05-standar-teknis-interoperabilitas/skema-mikro-se2026-dan-dtsen.md).
