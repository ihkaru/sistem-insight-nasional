# Audit & Pengayaan Otomatis (Pre-Filled) Daftar Data Daerah (DDD) & Data Prioritas (DDP) 23 OPD Kabupaten Mempawah

**Tanggal Audit & Pengayaan:** `2026-12-20`  
**Sumber Asli (*Read-Only*, Tidak Dimodifikasi):** Google Sheet Kertas Kerja Walidata Diskominfo (`Daftar Data Per PD Kab Mempawah.xlsx`, ID `1K_ibr3X_EGc2guJyh4NNcu_t1qGDjMje`, tab tautan awal `gid=633484790` / `DISDIKPORAPAR`) — `modifiedTime` diverifikasi tetap utuh (`2026-12-18T09:18:33.666Z`).  
**Salinan BARU Hasil Pengayaan (Siap Review Walidata & OPD):** [`[SALINAN BARU - PRE-FILLED SIN] DDD & DDP Kab. Mempawah 23 OPD (Review)`](https://docs.google.com/spreadsheets/d/127rx_-AX5GldbCEzqKfdM5r3TeQiVmpLGpibBRVQlrA/edit?usp=drivesdk) *(26 tab: 3 tab ringkasan/antrean + 23 tab OPD; seluruh kolom kode diformat teks `@` agar tidak rusak notasi ilmiah)*.  
**Data Audit Mesin-Terbaca (Anonim):** [`audit-ddd-ddp-23-opd-mempawah.json`](audit-ddd-ddp-23-opd-mempawah.json)  
**Skrip Reproducible:** [`scripts/enrich-ddd-ddp-mempawah.py`](../../../../../scripts/enrich-ddd-ddp-mempawah.py)

> [!IMPORTANT]
> **Pagar Privasi & Tata Kelola (`EA-02` & `EA-09`).** Seluruh nama personal, akun Google/author komentar, dan nomor telepon dari kanal koordinasi operasional (*grup WhatsApp Tenaga Entri Data SDI Mempawah*) telah dianonimkan menjadi peran jabatan (`Walidata Diskominfo`, `Pembina Data BPS`, `PIC Dinkes-PPKB`, `PIC Disperindagnaker`, `Tenaga Entri OPD`). Tidak ada baris data asli yang ditimpa pada spreadsheet sumber.

---

## 1. Ringkasan Eksekutif & Lonjakan Keterisian (*Before vs After*)

| Metrik Audit (`23` Tab OPD, `N = 3.813` Baris) | Sebelum (*As-Is* Sumber) | Sesudah (*Pre-Filled* Salinan Baru) | Dampak Operasional |
|---|---:|---:|---|
| **`Kode Indikator` (`DSSD SIPD`)** | `16` (`0,4%`) | **`3.140` (`82,3%`)** | **`+3.124` baris terisi otomatis** lewat pencocokan tepat katalog DSSD `6102` |
| **`Kode Urusan` & `Bidang Urusan`** | `424` (`11,1%`) | **`3.532` (`92,6%`)** | **`+3.108` baris terisi otomatis** + normalisasi penamaan urusan |
| **`Kode Standar Data` Notasi Ilmiah Rusak** | `93` rusak (`2.5010015E7`) | **`0` rusak (`93/93` diperbaiki)** | **`84/100` kode langsung terverifikasi** cocok dengan **Kepka BPS `996/2025`** |
| **Kandidat Tepat `SDSN` (`Kepka 996/2025`)** | — | **`+5` saran baru** | Mengisi `SIN_Saran_Kode_SDSN`, `Konsep`, & `Ukuran` |
| **Tautan `Link Portal Daerah` (Bank Oneda)** | `345` (`9,0%`) | **`345` asli + `125` saran** | Dicocokkan ketat per slug OPD terhadap `426` dataset CKAN *live* |
| **Tautan `subkegiatan` APBD & Realisasi `2025`** | Tidak tersedia di sheet | **`2.885` subkeg / `1.936` angka `2025`** | Menjembatani DDD OPD langsung ke anggaran SIPD |
| **Data Prioritas (`ID DDP`)** | `113` (`3,0%`) | `40` link Daerah / `24` link `data.go.id` | **`73` belum link Bank Oneda**, **`89` belum link `data.go.id`**, `+4` saran CKAN |
| **OPD dengan `0` Baris `ID DDP`** | **`5` OPD** | Ditandai **`P1`** di tab ringkasan | `BPKAD`, `BPPRD`, `BAPPERIDA`, `INSPEKTORAT`, `SATPOLPP` |
| **Kualitas & Catatan Klarifikasi** | `131` inti kosong, `1` typo `"FF"`, `3` typo RAD | Ditandai di tab `00_ANTREAN_RAGU_ANOMALI` | **`8` komentar sel `"ragu-ragu"`** dianonimkan untuk klarifikasi cepat |

---

## 2. Kaitan Strategis dengan Tujuan Sistem Insight Nasional

1. **Bukti Empiris Beban `SK 354/2025`:** Satu tenaga entri di `DISDIKPORAPAR` diminta mengelola **`742` baris × `24` kolom (`17.808` sel)** tanpa alat bantu otomatis. Skema *pre-filled* ini menurunkan beban OPD dari "mengisi dari nol" menjadi **"mereviu hasil otomatis (`<= 1` jam)"**, sekaligus memperkuat argumen pembaruan 2-lapis pada [`08-draf-pembaruan-sk-354-tenaga-entri-sdi.md`](../paket-quick-win-2026/08-draf-pembaruan-sk-354-tenaga-entri-sdi.md).
2. **Menyatukan Dua Silo Data Lokal:** Menghubungkan indikator e-Walidata yang sebelumnya hanya terkelompok per *urusan* ([`audit-dssd-sipd-ewalidata-6102.md`](audit-dssd-sipd-ewalidata-6102.md)) langsung ke **`23` OPD pemiliknya**, **`2.885` baris bertaut `subkegiatan` APBD**, dan **426 dataset Bank Oneda CKAN**.
3. **Menutup Gap EPSS `2026` (`B-365`) & Mandat `UU No. 28/2026`:** Daftar Data Daerah & Prioritas yang rapi menjadi lampiran langsung pengesahan **Forum SDI (`40302`)** & **Renaksi SDI 2027–2029 (`50301`)**, serta mendukung kewajiban klasifikasi keterbukaan data dan 8 unsur metadata sebelum `3 Nov 2027`.
4. **Menunggangi Kanal Operasional Nyata (*Sekali Dayung*, `EA-09`):** Bantuan ini menempel langsung pada proses penagihan yang sedang berjalan di **grup WhatsApp Tenaga Entri Data SDI Mempawah** — tanpa membuat aplikasi, rapat, atau formulir baru.

---

## 3. Rincian Audit & Hasil *Pre-Fill* per 23 OPD

Kolom `DDP (Daerah/SDI)` menunjukkan jumlah baris `ID DDP` (jumlah bertaut Bank Oneda / jumlah bertaut `data.go.id`).

| Tab OPD | Peran Pembinaan | Baris | DDP (Daerah/SDI) | Kode Ind (Asli → Pre-Fill) | Urusan (Asli → Pre-Fill) | Bertaut Subkeg | Fix Sci / SDSN 996 | Saran CKAN | Ragu | Prio |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|
| `BKPSDM` | Gelombang Pembinaan 2027 | 85 | 2 (0/0) | 0 → **56** | 29 → **85** | 56 | 28 / 27 | 2 | 0 | P2 |
| `BPBD` | Gelombang Pembinaan 2027 | 107 | 5 (1/0) | 5 → **98** | 13 → **106** | 88 | 1 / 0 | 0 | 0 | P2 |
| `BPKAD` | Lokus Emas EPSS 2028 | 70 | 0 (0/0) | 3 → **66** | 7 → **70** | 63 | 0 / 0 | 0 | 0 | P1 |
| `BPPRD` | Mitra PAD / Fiskal 2027 | 26 | 0 (0/0) | 0 → **21** | 5 → **26** | 21 | 0 / 0 | 0 | 0 | P1 |
| `BAPPERIDA` | Koordinator Forum SDI & Prioritas LK-01 | 66 | 0 (0/0) | 0 → **61** | 5 → **66** | 59 | 0 / 0 | 0 | 0 | P1 |
| `DISDUKCAPIL` | Mitra Data Induk & DTSEN | 61 | 1 (0/0) | 0 → **45** | 16 → **61** | 45 | 2 / 2 | 0 | 0 | P2 |
| `DINKESPPKB` | Lokus EPSS 2026 | 413 | 29 (10/10) | 0 → **220** | 193 → **413** | 207 | 15 / 15 | 8 | 0 | P2 |
| `DPUPR` | Gelombang Pembinaan 2027 | 261 | 8 (2/2) | 0 → **228** | 29 → **257** | 222 | 5 / 5 | 2 | 0 | P2 |
| `DPMKUKMPTSP` | Lokus Emas EPSS 2028 | 87 | 3 (2/2) | 0 → **63** | 9 → **72** | 63 | 1 / 0 | 0 | 0 | P1 |
| `DISKOMINFO` | Walidata Daerah & Co-Operator Coding Agent | 110 | 2 (1/1) | 6 → **104** | 29 → **110** | 100 | 0 / 0 | 0 | 0 | P2 |
| `DISDIKPORAPAR` | Gelombang Pembinaan 2027 | 742 | 7 (5/5) | 0 → **670** | 2 → **672** | 478 | 13 / 10 | 86 | 0 | P1 |
| `DISHUBLH` | Gelombang Pembinaan 2027 | 249 | 14 (0/0) | 0 → **233** | 0 → **233** | 222 | 1 / 0 | 4 | 0 | P2 |
| `Disperindagnaker` | Lokus EPSS 2026 & TPID/TPT | 126 | 4 (1/0) | 1 → **89** | 37 → **126** | 87 | 12 / 12 | 2 | 0 | P2 |
| `DISPUSSIP` | Prioritas LK-01 & IPLM | 67 | 2 (0/0) | 0 → **55** | 0 → **55** | 55 | 3 / 1 | 0 | 0 | P2 |
| `DPKPP` | Prioritas Volume & Pangan | 576 | 18 (8/0) | 0 → **500** | 0 → **500** | 498 | 6 / 6 | 15 | 4 | P2 |
| `DISPERKIMTAN` | Gelombang Pembinaan 2027 | 149 | 7 (1/0) | 1 → **139** | 5 → **143** | 135 | 0 / 0 | 1 | 2 | P2 |
| `DINSOSPPPAPMPEMDES` | Prioritas LK-01 & Kemiskinan/Desa | 189 | 4 (3/0) | 0 → **150** | 0 → **150** | 145 | 1 / 1 | 3 | 1 | P2 |
| `INSPEKTORAT` | Validator LPPD (PP 13/2019 Ps.10) | 18 | 0 (0/0) | 0 → **14** | 0 → **14** | 14 | 0 / 0 | 0 | 0 | P1 |
| `RSUD dr. RUBINI` | Prioritas Layanan Kesehatan | 110 | 2 (2/0) | 0 → **74** | 0 → **74** | 73 | 1 / 1 | 1 | 0 | P3 |
| `SETDA` | Prioritas LK-01 & Tata Kelola | 197 | 3 (2/2) | 0 → **178** | 19 → **197** | 178 | 3 / 3 | 1 | 1 | P2 |
| `KESBANGPOL` | Gelombang Pembinaan 2027 | 2 | 1 (1/1) | 0 → **0** | 0 → **0** | 0 | 0 / 0 | 0 | 0 | P3 |
| `SATPOLPP` | Gelombang Pembinaan 2027 | 42 | 0 (0/0) | 0 → **28** | 14 → **42** | 28 | 0 / 0 | 0 | 0 | P1 |
| `SETDPRD` | Gelombang Pembinaan 2027 | 60 | 1 (1/1) | 0 → **48** | 12 → **60** | 48 | 1 / 1 | 0 | 0 | P3 |

---

## 4. Struktur 26 Tab pada Salinan Baru Google Sheet

1. **`00_RINGKASAN_23_OPD`:** Dasbor ringkasan per OPD lengkap dengan rumus `SUM`, perbandingan *before/after*, status DDP, dan tingkat prioritas (`P1`–`P3`).
2. **`00_PRIORITAS_DDP_113`:** Daftar kerja fokus `113` indikator Data Prioritas, diurutkan dari yang **belum bertaut ke Bank Oneda & `data.go.id`**.
3. **`00_ANTREAN_RAGU_ANOMALI`:** Antrean khusus untuk `8` baris berkomentar `"ragu-ragu"`, `93` kode standar data yang telah diperbaiki dari notasi ilmiah, `1` typo risiko `"FF"`, `3` perbaikan kapitalisasi RAD, dan `131` baris dengan kolom inti kosong.
4. **23 Tab OPD:** Seluruh kolom asli dipertahankan utuh (termasuk kolom tambahan `ada/tidak` pada `BKPSDM`), ditambah `17` kolom pengayaan `SIN_*` berwarna hijau toska (*auto-fill*, tautan subkegiatan APBD, realisasi 2025, verifikasi SDSN `Kepka 996/2025`, saran tautan Bank Oneda, dan catatan perbaikan).

---

## 5. Draf Pesan Siap Kirim ke Walidata Diskominfo *(Opsional)*

> *Assalamualaikum/Selamat pagi rekan-rekan Walidata Diskominfo. Untuk membantu meringankan pengisian Daftar Data Daerah & Data Prioritas bagi 23 OPD tanpa mengubah spreadsheet asli, kami dari BPS menyiapkan **salinan baru versi pre-filled** hasil pencocokan otomatis dengan katalog SIPD e-Walidata, SDSN Kepka 996/2025, dan Bank Oneda:*  
> *`https://docs.google.com/spreadsheets/d/127rx_-AX5GldbCEzqKfdM5r3TeQiVmpLGpibBRVQlrA/edit?usp=drivesdk`*  
> *Hasil bantuannya: `+3.124` Kode Indikator & `+3.108` Kode Urusan terisi otomatis, `93` Kode Standar Data yang sebelumnya berubah jadi notasi ilmiah (`E7`) sudah diperbaiki menjadi format teks, `125` kandidat tautan Bank Oneda sudah disarankan, serta ada tab khusus `00_PRIORITAS_DDP_113` dan `00_ANTREAN_RAGU_ANOMALI`. Silakan dicek dulu oleh Walidata sebelum dibagikan ke grup Tenaga Entri.*

---

## 6. Batasan & Langkah Berikutnya yang Perlu Konfirmasi Manusia

1. **Verifikasi 16 Kode Standar Data** yang belum ditemukan di JSON lokal `Kepka BPS 996/2025` (kemungkinan kode usulan baru atau merujuk `Kepka 846/2024`).
2. **Penetapan `ID DDP` pada `5` OPD nol-DDP** (terutama **`BPKAD`** sebagai Lokus Emas EPSS 2028 dan **`BAPPERIDA`** sebagai Koordinator Forum SDI) agar mengarah pada indikator dampak RPJMD 2025–2029.
3. **Konfirmasi `16` kandidat *fuzzy match* DSSD** (`SIN_Match_DSSD = FUZZY_REVIEW`) dan `125` saran tautan Bank Oneda sebelum disalin balik ke kertas kerja resmi Diskominfo.
4. **Klarifikasi `8` baris berkomentar `"ragu-ragu"`** pada `DPKPP` (`4`), `DISPERKIMTAN` (`2`), `DINSOSPPPAPMPEMDES` (`1`), dan `SETDA` (`1`).
