# Siklus Perencanaan, Penganggaran, & Pelaporan Daerah (Dasar Hukum Kegiatan Rutin yang Dapat Ditunggangi)

Terakhir diverifikasi: `2026-12-04` (tenggat dikutip langsung dari teks PDF di [`extracted/`](./extracted/), bukan dari ringkasan web)

Dokumen ini menjawab satu pertanyaan arsitektural: **kegiatan rutin apa yang sudah diwajibkan hukum, kapan tenggatnya, dan di mana data statistik sudah diminta**, sehingga Sistem Insight Nasional dapat menempel pada kegiatan itu (prinsip *Sekali Dayung*, lihat [`GEMINI.md`](../../../../GEMINI.md) §7) dan bukan menambah beban baru bagi OPD. Penerapannya per kegiatan ada di [`peta-kegiatan-rutin-tunggangan.md`](../../03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md).

## 1. Berkas Sumber (`raw/` + `extracted/`)

| Instrumen | Berkas | Peran dalam siklus |
|---|---|---|
| **Permendagri No. 86 Tahun 2017** | [`Permendagri-86-2017-Perencanaan-Pembangunan-Daerah.pdf`](./raw/Permendagri-86-2017-Perencanaan-Pembangunan-Daerah.pdf) | Tahapan RPJPD, RPJMD, Renstra, RKPD, Renja, Forum Perangkat Daerah, dan Musrenbang berjenjang. |
| **PP No. 12 Tahun 2019** | [`PP-12-2019-Pengelolaan-Keuangan-Daerah.pdf`](./raw/PP-12-2019-Pengelolaan-Keuangan-Daerah.pdf) | KUA-PPAS, RKA, Raperda APBD, perubahan APBD, pertanggungjawaban. |
| **PP No. 13 Tahun 2019** | [`PP-13-2019-Laporan-dan-Evaluasi-Penyelenggaraan-Pemda.pdf`](./raw/PP-13-2019-Laporan-dan-Evaluasi-Penyelenggaraan-Pemda.pdf) | LPPD, LKPJ, RLPPD, dan EPPD. |
| **Permendagri No. 14 Tahun 2026** | [`Permendagri-14-2026-Pedoman-RKPD-2027.pdf`](./raw/Permendagri-14-2026-Pedoman-RKPD-2027.pdf) | Pedoman RKPD 2027 (versi paling mutakhir). Lampirannya memuat urusan statistik, lihat §3. |
| **Perpres No. 12 Tahun 2025** | [`Perpres-12-2025-RPJMN-2025-2029.pdf`](./raw/Perpres-12-2025-RPJMN-2025-2029.pdf) | RPJMN 2025–2029 (hanya batang tubuh, `9.478` karakter; lampiran tidak diunggah). |

## 2. Tenggat Siklus Tahunan (Terverifikasi dari Teks Pasal)

| Tahap | Tenggat | Dasar (teks PDF) |
|---|---|---|
| Surat edaran Kepala Daerah ke Perangkat Daerah untuk rancangan awal Renja/RKPD (memuat indikator, target kinerja, pagu indikatif) | Paling lambat minggu kedua **Februari** | Permendagri 86/2017 (bagian Rancangan Awal RKPD, sebelum Pasal 84) |
| Musrenbang RKPD kabupaten/kota **di kecamatan** | Paling lambat minggu kedua **Februari** | Permendagri 86/2017 Pasal 94 ayat (3) |
| Musrenbang RKPD **kabupaten/kota** | Paling lambat minggu keempat **Maret** | Permendagri 86/2017 Pasal 94 ayat (4) |
| Rancangan RKPD kabupaten/kota selesai | Paling lambat minggu pertama **April** | Permendagri 86/2017 Pasal 88 ayat (2) |
| Rancangan akhir RKPD | Paling lambat akhir **Mei** | Permendagri 86/2017 (bagian Perumusan Rancangan Akhir RKPD) |
| Penetapan RKPD | Bulan **Juni** (untuk RKPD 2027: Gubernur paling lambat Juni 2026; Bupati/Wali Kota paling lambat 7 hari kerja setelah RKPD provinsi) | Permendagri 14/2026 (Pasal 11 dst.) |
| Penyusunan perubahan RKPD | Dimulai paling lambat minggu pertama **Juni** tahun berjalan | Permendagri 14/2026 |
| Rancangan KUA-PPAS disampaikan ke DPRD | Paling lambat minggu kedua **Juli** | PP 12/2019 (bagian KUA-PPAS) |
| Kesepakatan KUA-PPAS (Kepala Daerah dan pimpinan DPRD) | Paling lambat minggu kedua **Agustus** | PP 12/2019 |
| Perubahan KUA-PPAS (APBD Perubahan): disampaikan, lalu disepakati | Minggu pertama **Agustus**, lalu minggu kedua **Agustus** | PP 12/2019 |
| Persetujuan bersama Raperda APBD | Paling lambat **1 bulan sebelum** tahun anggaran dimulai | PP 12/2019 |
| LPPD dan LKPJ | Paling lambat **3 bulan setelah** tahun anggaran berakhir (akhir **Maret**) | PP 13/2019 |

## 3. Titik Data Statistik yang Sudah Diwajibkan (Pintu Masuk Tunggangan)

1. **IPS sudah menjadi indikator RKPD.** Lampiran Permendagri 14/2026 memuat urusan pemerintahan bidang statistik dengan outcome prioritas *Tercapainya kolaborasi, integrasi, dan standardisasi dalam Penyelenggaraan Sistem Statistik Nasional*, indikator **Indeks Pembangunan Statistik (IPS)** satuan *Poin*, serta program **Penyelenggaraan Statistik Sektoral** dengan subkegiatan *Peningkatan Kualitas Statistik Sektoral* dan *Pengelolaan Kegiatan Statistik Sektoral dalam Sistem Statistik Nasional*. **Inferensi (belum dikonfirmasi ke Bapperida/BPKAD):** pembinaan statistik sektoral dan perbaikan skor EPSS punya pijakan untuk dimasukkan lewat program/subkegiatan yang sudah ada di RKPD/APBD, tanpa perlu mata anggaran baru. Tabel lampiran terekstrak berantakan (kolom bertumpuk), sehingga kode program/subkegiatan persisnya wajib dicek ke PDF asli sebelum dikutip di dokumen perencanaan.
2. **LPPD mewajibkan pengumpulan data sesuai indikator kinerja.** PP 13/2019: kepala daerah wajib menyelenggarakan pengumpulan dan pengolahan data yang diperlukan sesuai indikator kinerja LPPD; data tersebut wajib diverifikasi atau divalidasi **inspektorat daerah**; penyampaiannya melalui sistem informasi elektronik daring.
3. **RKPD diinput dan diproses melalui SIPD** (Permendagri 14/2026), sehingga SIPD-RI adalah kanal resmi yang sama dengan modul e-Walidata yang sudah diaudit di repo ini (`5.338` indikator DSSD).
4. **Permendagri 14/2026 memuat sasaran pembangunan nasional** (antara lain tingkat kemiskinan, kemiskinan ekstrem, rasio Gini, dan tingkat pengangguran terbuka) serta tabel outcome prioritas per urusan yang harus diturunkan oleh RKPD. Kesesuaiannya dengan 26 target RPJMD Mempawah belum dipetakan satu per satu (lihat `PH-0019F` di roadmap).

## 4. Celah Dokumen yang Masih Terbuka

| Dokumen | Status | Tindak lanjut |
|---|---|---|
| **Permendagri No. 17 Tahun 2026** (Pedoman APBD TA 2027) | Disebut hasil pencarian web, tetapi **tidak ditemukan di BPK** saat dicek `2026-12-04` (pencarian BPK hanya mengembalikan Perbup/Pergub lain). **Tidak boleh dikutip sebagai fakta** sebelum PDF resminya diperoleh. | `[HUMAN]` unduh dari JDIH Kemendagri/peraturan.go.id, lalu daftarkan di katalog. |
| Permendagri No. 114 Tahun 2014 (pembangunan desa), Musdes/RKPDes | Belum diunduh. Jadwal Musrenbang Desa pada jawaban web bersifat sekunder. | `[AGENT]` unduh bila ada di BPK; verifikasi tenggat dari teks. |
| SAKIP (Perpres No. 29 Tahun 2014 dan pedoman evaluasi AKIP) | Belum diunduh. | `[AGENT]` unduh dan petakan kaitan indikator kinerja dengan IPS/TPSS. |
| Lampiran penuh RPJMN 2025–2029 | Tidak diunggah (ukuran). | Cukup bila diperlukan, ambil per-bab saja. |
| Kalender Musrenbang/Forum Perangkat Daerah Mempawah 2027 | Belum ada. Tenggat nasional di §2 adalah batas paling lambat, bukan jadwal lokal. | `[HUMAN]` minta jadwal ke Bapperida. |
