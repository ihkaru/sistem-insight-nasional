# Daftar & Audit Penuh 23 OPD Produsen Data Kabupaten Mempawah (`satudata.mempawahkab.go.id`)

Sumber terverifikasi langsung dari:
1. Audit paginasi CKAN API (`https://satudata.mempawahkab.go.id/api/3/action/package_search`) dan daftar resmi organisasi (`organization_list?all_fields=true`) pada `2026-12-04` (arsip mentah: [`audit-ckan-mempawah-2026-12-04.json`](audit-ckan-mempawah-2026-12-04.json)).
2. Pemetaan awal Kamus SDS OPD Mempawah ke Kode SDSN Kepka BPS 996/2025 (dari `knowledge-base/scripts/update_kamus_sds_with_sdsn.py`) serta target 26 indikator [`rpjmd-2025-2029-target-indikator-kem-ppkf.md`](../regulasi/rpjmd-2025-2029-target-indikator-kem-ppkf.md).

## Ringkasan Kuantitatif Ekosistem As-Is Bank Oneda
- **Total Organisasi Terdaftar di CKAN (`organization_list`):** **23 Organisasi** *(100% sama dengan 23 organisasi pada `package_search`; 0 organisasi tanpa dataset)*.
- **Total Dataset Terpublikasi:** **426 Dataset** *(0 dataset tanpa resource)*.
- **Total Berkas Resource:** **3.915 Berkas** (`XLSX`: 1.840 | `CSV`: 1.818 | `csv`: 122 | `xlsx`: 119 | `XLS`: 16).
- **Catatan Bug API Laravel CKAN:** Field `package_count` pada endpoint `organization_list` mengembalikan `0` untuk seluruh OPD, sehingga penghitungan volume dataset per OPD wajib dilakukan melalui agregasi `package_search`.
- **Variasi Nomenklatur CKAN vs Istilah Lapangan:**
  - `badan-perencanaan-pembangunan-daerah` (slug CKAN lama `bappeda`) memiliki judul resmi **`Badan Perencanaan Pembangunan, Riset, dan Inovasi Daerah`** (**Bapperida**).
  - `badan-kepegawaian-dan-sumber-daya-manusia` sering disebut **BKPSDM** (`Badan Kepegawaian dan Pengembangan SDM`) di dokumen lokal/Kamus SDS.
  - `badan-pengelola-pajak-dan-retribusi-daerah` sering disingkat **BPPRD**.
  - `dinsospppapmpemdes` tampil di CKAN sebagai **`DINSOSPPPAPMPEMDES`** (sering ditulis **Dinsos P3APMPD** / *Dinas Sosial, PPPAPM dan Pemdes*).

---

## Peta Lengkap 23 Organisasi CKAN, Variabel Unggulan SDSN, & Keterkaitan RPJMD 2025–2029

| No | Slug CKAN (`name`) | Nama Resmi Organisasi di CKAN (`title`) & Alias | Dataset | Resource | Variabel Unggulan & Kode SDSN (`Kamus SDS`) | Keterkaitan RPJMD 2025–2029 / Peran EPSS |
|---:|---|---|---:|---:|---|---|
| 1 | `dinas-kesehatan-pengendalian-penduduk-dan-keluarga-berencana` | Dinas Kesehatan, Pengendalian Penduduk dan Keluarga Berencana *(Dinkes-PPKB)* | 121 | 1.530 | Prevalensi Stunting pada Balita (`SDSN [10410162]`) | Prevalensi Stunting, UHH, Indeks Pembangunan Keluarga; **Lokus EPSS 2024/2026** |
| 2 | `dinas-pertanian-ketahanan-pangan-dan-perikanan` | Dinas Pertanian, Ketahanan Pangan dan Perikanan *(Distan KPKP)* | 65 | 387 | Produksi Padi Sawah dan Ladang (`Standar Daerah`) | Sektor primer PDRB; masih ada 9 berkas `XLS` |
| 3 | `rsud-dr-rubini` | RSUD dr. Rubini | 39 | 404 | Jumlah Kunjungan Pasien RSUD (`Standar Daerah`) | Akses kesehatan & UHH; inkonsistensi kapitalisasi format tinggi |
| 4 | `dinas-penanaman-modal-koperasi-ukm-dan-pelayanan-terpadu-satu-pintu` | Dinas Penanaman Modal, Koperasi UKM dan Pelayanan Terpadu Satu Pintu *(DPMPTSPKUKM)* | 25 | 134 | Jumlah Izin Usaha / NIB Diterbitkan (`SDSN [23010100]`) | Realisasi Investasi PMA/PMDN, Indeks Pelayanan Publik; **Lokus Emas EPSS 2028** |
| 5 | `dinas-pendidikan-pemuda-olahraga-dan-pariwisata` | Dinas Pendidikan, Pemuda, Olahraga dan Pariwisata *(Disdikporapar)* | 24 | 134 | Jumlah Ruang Kelas Menurut Kondisi (`SDSN [10310066]`) | Rata-Rata & Harapan Lama Sekolah (Misi 2) |
| 6 | `dinsospppapmpemdes` | DINSOSPPPAPMPEMDES *(Dinsos P3APMPD)* | 21 | 58 | *(Belum mengisi LK-01 pada Kamus SDS)* | Tingkat Kemiskinan, Indeks Pembangunan Gender; masih ada 7 berkas `XLS` |
| 7 | `dinas-perindustrian-perdagangan-dan-tenaga-kerja` | Dinas Perindustrian, Perdagangan dan Tenaga Kerja *(Disperindagnaker)* | 20 | 223 | Jumlah Pencari Kerja Terdaftar AK-1 (`SDSN [10210029]`) | Tingkat Pengangguran Terbuka (**disorot di KEM-PPKF**); **Lokus EPSS 2024/2026** |
| 8 | `sekretariat-daerah` | Sekretariat Daerah *(Setda)* | 17 | 198 | *(Belum mengisi LK-01 pada Kamus SDS)* | Indeks Reformasi Birokrasi, SAKIP, Indeks Pelayanan Publik |
| 9 | `dinas-perhubungan-dan-lingkungan-hidup` | Dinas Perhubungan dan Lingkungan Hidup *(Dishub-LH)* | 13 | 99 | Jumlah Timbulan Sampah (`SDSN [31010153]`) | Indeks Kualitas Lingkungan Hidup (Misi 3) |
| 10 | `dinas-perpustakaan-dan-kearsipan` | Dinas Perpustakaan dan Kearsipan *(Dispusip)* | 13 | 164 | *(Belum mengisi LK-01 pada Kamus SDS)* | Indeks Pembangunan Literasi Masyarakat (Misi 2) |
| 11 | `dinas-pekerjaan-umum-dan-penataan-ruang` | Dinas Pekerjaan Umum dan Penataan Ruang *(DPUPR)* | 10 | 76 | Panjang Jalan Kabupaten Menurut Kondisi (`SDSN [24410046]`) | Indeks Infrastruktur, Persentase Jalan Mantap (Misi 3) |
| 12 | `badan-penanggulangan-bencana-daerah` | Badan Penanggulangan Bencana Daerah *(BPBD)* | 8 | 64 | Jumlah Kejadian Bencana Daerah (`SDSN [31010045]`) | Indeks Ketahanan Daerah (Misi 3) |
| 13 | `sekretariat-dprd` | Sekretariat DPRD *(Setwan)* | 8 | 102 | Jumlah Pelaksanaan Rapat Paripurna DPRD (`Standar Daerah`) | Tata kelola legislasi daerah |
| 14 | `dinas-perumahan-kawasan-permukiman-dan-pertanahan` | Dinas Perumahan, Kawasan Permukiman dan Pertanahan *(Disperkimtan)* | 7 | 58 | Jumlah RTLH Terverifikasi (`SDSN [10710076]`) | Rasio Rumah Layak Huni (Misi 3) |
| 15 | `badan-pengelola-pajak-dan-retribusi-daerah` | Badan Pengelola Pajak dan Retribusi Daerah *(BPPRD)* | 6 | 58 | Jumlah Retribusi Daerah (`SDSN [25010026]`) | Kemandirian fiskal / PAD |
| 16 | `badan-kepegawaian-dan-sumber-daya-manusia` | Badan Kepegawaian dan Sumber Daya Manusia *(BKPSDM)* | 6 | 52 | Jumlah Pegawai ASN (`SDSN [25010050]`) | Indeks Sistem Merit (Misi 1) |
| 17 | `dinas-kependudukan-dan-pencatatan-sipil` | Dinas Kependudukan dan Pencatatan Sipil *(Disdukcapil)* | 4 | 28 | Kepemilikan Akta Kelahiran Anak 0–17 Th (`SDSN [25010031]`) | Data induk kependudukan & DTSEN |
| 18 | `satuan-polisi-pamong-praja` | Satuan Polisi Pamong Praja *(Satpol PP)* | 4 | 28 | Jumlah Pelanggaran Perda Ditindaklanjuti (`SDSN [10810028]`) | Ketertiban umum |
| 19 | `inspektorat-daerah` | Inspektorat Daerah | 4 | 28 | Nilai SAKIP (`Standar Daerah`) | Nilai SAKIP, MCP KPK, Indeks RB (Misi 1) |
| 20 | `badan-perencanaan-pembangunan-daerah` | Badan Perencanaan Pembangunan, Riset, dan Inovasi Daerah *(Bapperida, slug lama Bappeda)* | 3 | 10 | *(Belum mengisi LK-01 pada Kamus SDS)* | **Koordinator Forum SDI**; pengampu RPJPD/RPJMD & makro ekonomi |
| 21 | `badan-kesatuan-bangsa-dan-politik` | Badan Kesatuan Bangsa dan Politik *(Bakesbangpol)* | 3 | 36 | Jumlah Ormas Terdaftar (`Standar Daerah`) | Stabilitas sosial politik |
| 22 | `badan-pengelola-keuangan-dan-aset-daerah` | Badan Pengelola Keuangan dan Aset Daerah *(BPKAD)* | 3 | 19 | Realisasi Pendapatan Daerah (`SDSN [25010023]`) | Indeks Pengelolaan Keuangan Daerah; **Lokus Emas EPSS 2028** *(baru 3 dataset -> prioritas tinggi)* |
| 23 | `dinas-komunikasi-dan-informatika` | Dinas Komunikasi dan Informatika *(Diskominfo)* | 2 | 25 | Indeks SPBE (`Standar Daerah`) | Indeks SPBE (Misi 1); **Walidata Bank Oneda & SIPD** |

---

## Temuan Strategis untuk Tahap Desain Arsitektur *To-Be*
1. **Keterkaitan Langsung 23 CKAN Slug ↔ RPJMD 2025–2029:** Hampir seluruh **26 indikator Tabel 3.3 RPJMD** memiliki pasangan jelas antara data dasar BPS dan dataset sektoral pada 23 organisasi CKAN, termasuk **Tingkat Pengangguran Terbuka** (`Sakernas BPS` + `Disperindagnaker`) serta **IPKD** (`BPKAD`) dan **Realisasi Investasi PMA/PMDN** (`DPMPTSPKUKM`) sebagai 2 Lokus Emas EPSS 2028.
2. **4 OPD Prioritas Pelengkapan Kamus SDS / LK-01:** `dinsospppapmpemdes`, `dinas-perpustakaan-dan-kearsipan`, `badan-perencanaan-pembangunan-daerah` (Bapperida), dan `sekretariat-daerah` tercatat belum mengisi LK-01 pada `Kamus SDS Hari 2`, sehingga perlu prioritas pendampingan menjelang Pembinaan Statistik Sektoral 2027.
3. **Standardisasi Format:** Masih terdapat 241 resource berformat huruf kecil (`csv`/`xlsx`) dan 16 resource lawas `XLS` (`Dinas Pertanian` 9, `DINSOSPPPAPMPEMDES` 7) yang perlu dinormalisasi oleh pipeline ingestion.
