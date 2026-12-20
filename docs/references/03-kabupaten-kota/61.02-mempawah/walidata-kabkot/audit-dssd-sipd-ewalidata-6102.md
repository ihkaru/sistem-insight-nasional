# Audit Ekspor Publik DSSD SIPD e-Walidata Kabupaten Mempawah (`6102`)

**Tanggal Verifikasi:** `2026-12-04`  
**Sumber Publik Resmi:** Portal Publikasi DSSD SIPD e-Walidata Kemendagri (`https://sipd.go.id/ewalidata/<build_hash>/?m=public_dssd_tabel`, endpoint JSON `f=ajax_get_indikator`, `kodelokasi=6102`)  
**Katalog JSON Terkurasi:** [`dssd-sipd-ewalidata-6102-catalog.json`](dssd-sipd-ewalidata-6102-catalog.json) (`5.338` indikator kabupaten dari `7.174` total katalog nasional)

---

## 1. Catatan Teknis Akses & Temuan Bug Redirect `lastprint`

- Endpoint `?m=public_dssd_tabel&f=lastprint` pada portal SIPD mengembalikan `HTTP 302 Found` dengan header redirect rusak `location: https://&print=1&length=1000000` sehingga unduhan cetak dari browser gagal.
- Sebaliknya, halaman induk `?m=public_dssd_tabel` merespons **`HTTP 200 OK` tanpa login SSO** dan menyediakan endpoint JSON resmi `f=ajax_get_indikator` (plus `ajax_get_urusan` dan `ajax_get_tag_data`) yang dapat ditarik bersih secara terpaginasi.

---

## 2. Profil Keterisian Tahun (`2017–2026`) pada Kewenangan Kabupaten (`N = 5.338`)

Dari `7.174` entri katalog nasional pada tabel `6102`, sebanyak **`5.338` indikator bertanda kewenangan kabupaten (`is_kabupaten == "1"`)** (sisanya `1.836` indikator adalah kewenangan provinsi/kekhususan Aceh/Papua/DKI). Tingkat keterisian aktual pada `5.338` indikator kabupaten:

| Tahun | Terisi Total (Non-Kosong) | % Terisi (`N=5.338`) | Nilai Non-Nol | Bernilai `0` | Kosong / `n/a` / `N/A` / `None` |
|---|---:|---:|---:|---:|---:|
| `2017`–`2019` | `0` | `0,0%` | `0` | `0` | `5.338` |
| `2020` | `2.356` | `44,1%` | `1.557` | `799` | `2.982` |
| `2021` | `2.204` | `41,3%` | `1.473` | `731` | `3.134` |
| `2022` | `2.247` | `42,1%` | `1.510` | `737` | `3.091` |
| `2023` | `2.691` | `50,4%` | `1.914` | `777` | `2.647` |
| **`2024`** | **`2.645`** | **`49,6%`** | **`1.802`** | `843` | `2.693` |
| **`2025`** | **`2.166`** | **`40,6%`** | **`1.496`** | `670` | `3.172` |
| `2026` | `0` | `0,0%` | `0` | `0` | `5.338` |

> **Observasi Kritis:** Keterisian `2025` turun **`479` indikator** dibanding `2024` (`2.645 -> 2.166`), terutama di urusan **Pendidikan**, **Pekerjaan Umum & Penataan Ruang**, dan **Perumahan & Kawasan Permukiman**.

---

## 3. Profil Top Urusan & Kesenjangan Bank Oneda CKAN

Sebanyak **`7.532` kode `subkegiatan` APBD/SIPD unik** terhubung langsung ke indikator DSSD Mempawah. Rincian keterisian urusan utama (berdasarkan `tag_urusan` primer pada katalog `7.174`):

| Kode | Urusan Pemerintahan | Total | Terisi `2024` | Terisi `2025` | Bertaut Subkegiatan |
|---|---|---:|---:|---:|---:|
| `1.01` | Pendidikan | `846` | `453` | `156` | `472` |
| `1.03` | Pekerjaan Umum & Penataan Ruang (`DPUPR`) | `699` | `105` | `11` | `684` |
| `3.27` | Pertanian (`Distan KPKP`) | `397` | `238` | `269` | `394` |
| `1.05` | Ketenteraman, Ketertiban Umum & Linmas | `386` | `168` | `163` | `371` |
| `3.25` | Kelautan & Perikanan | `355` | `130` | `131` | `355` |
| `2.11` | Lingkungan Hidup | `339` | `115` | `134` | `325` |
| `2.15` | Perhubungan | `320` | `53` | `5` | `319` |
| `1.02` | Kesehatan (`Dinkes-PPKB`) | `301` | `233` | `235` | `276` |
| `1.04` | Perumahan & Kawasan Permukiman (`Disperkimtan`) | `272` | `95` | `0` | `272` |
| `1.06` | Sosial (`DINSOSPPPAPMPEMDES`) | `230` | `79` | `75` | `223` |
| `2.16` | Komunikasi & Informatika | `121` | `84` | `84` | `114` |
| `5.02` | Keuangan (`BPKAD` — *Lokus Emas 2028*) | `103` | `80` | `75` | `103` |
| `5.01` | Perencanaan (`Bapperida`) | `64` | `53` | `57` | `64` |
| `2.07` | Tenaga Kerja (`Disperindagnaker`) | `61` | `46` | `46` | `60` |
| `2.18` | Penanaman Modal (`DPMPTSPKUKM` — *Lokus Emas 2028*) | `40` | `19` | `19` | `40` |
| `2.20` | Statistik (`Diskominfo`) | `22` | `21` | `21` | `22` |

### Implikasi Arsitektural & Strategi Pembinaan 2027
1. **Bukti Ketimpangan Portal (`BPKAD`):** `BPKAD` (`5.02`) hanya menayangkan `3` dataset di Bank Oneda CKAN, namun sebenarnya mengisi **`75–80` indikator DSSD (`2024–2025`)** di SIPD e-Walidata yang seluruhnya terhubung ke kode `subkegiatan`. Sinkronisasi otomatis SIPD ↔ Bank Oneda akan langsung mendongkrak publikasi data fiskal.
2. **Pemisahan Peran Sumber Data (`Makro vs Output OPD`):** Pencarian indikator RPJMD makro seperti *Tingkat Pengangguran Terbuka*, *Kemiskinan*, dan *IPM* di katalog DSSD menghasilkan `0` entri terisi — menegaskan bahwa DSSD SIPD merekam **keluaran operasional OPD & subkegiatan APBD**, sedangkan indikator dampak makro dan intervensi mikro bersumber dari **BPS (`WebAPI` + `SE2026` + `DTSEN`)**.
3. **Pemetaan Resmi ke 23 OPD Pemilik (`AUD-DDD-01`):** Kertas kerja DDD/DDP Walidata Diskominfo (`3.813` baris) telah berhasil dipadankan `82,0%` (`3.127` baris) ke katalog ini sehingga menghasilkan pemetaan resmi indikator ↔ `23` OPD ↔ `2.885` baris bertaut `subkegiatan` APBD. Lihat [`audit-ddd-ddp-23-opd-mempawah.md`](audit-ddd-ddp-23-opd-mempawah.md).
