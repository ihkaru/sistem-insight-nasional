# Pemetaan Kesiapan Bukti Dukung 38 Indikator EPSS Kabupaten Mempawah (`PH-0051`)

> Total indikator dipetakan: **38** (`siap`: **34**, `parsial`: **1**, `belum`: **3**). Status `siap` berarti artefak teknis/templat sudah ada di repositori; pengesahan formal oleh pimpinan OPD/Walidata tetap mengikuti jalur `[HUMAN]`.

| Kode | Domain | Indikator EPSS | Lemah 2026? | Status Artefak | Aksi Kunci Menuju EPSS 2028 |
|---|---|---|:---:|:---:|---|
| `10101` | Prinsip SDI | Penerapan Standar Data Statistik (SDS) | - | `siap` | Lengkapi 4 OPD tersisa pada LK-01 SDS (Dinsos, Setda, Dispusip, Bapperida). |
| `10201` | Prinsip SDI | Penerapan Metadata Statistik (MS-Keg/Var/Ind) | - | `siap` | Pastikan MS-Kegiatan BPKAD & DPMPTSP-UKM berstatus Disetujui di INDAH. |
| `10301` | Prinsip SDI | Penerapan Interoperabilitas Data | - | `siap` | Migrasikan sisa berkas .xls & semicolon CSV ke CSV/XLSX standar terbuka. |
| `10401` | Prinsip SDI | Penerapan Kode Referensi & Data Induk | - | `belum` | Adopsi crosswalk 10-digit (Jongkat/Siantan) pada seluruh dataset Bank Oneda. |
| `20101` | Kualitas Data | Relevansi Data terhadap Pengguna | - | `siap` | Dokumentasikan log konsultasi kebutuhan data dengan pengguna di Forum SDI. |
| `20102` | Kualitas Data | Identifikasi Kebutuhan Data Prioritas | - | `siap` | Tetapkan Daftar Data Prioritas Mempawah 2027-2029 lewat SK Bupati. |
| `20201` | Kualitas Data | Penilaian Akurasi Data | Ya | `siap` | Lampirkan laporan `sin doctor` & kartu gerbang rilis pada tiap publikasi BPKAD/DPMPTSP-UKM. |
| `20301` | Kualitas Data | Penjaminan Aktualitas Data | Ya | `belum` | Sematkan klausul batas jeda rilis (<=6 bulan) di KAK kegiatan 2027. |
| `20302` | Kualitas Data | Pemantauan Ketepatan Waktu Diseminasi | Ya | `siap` | Terbitkan Advance Release Calendar (ARC) 2027 dan catat tanggal rilis aktual. |
| `20401` | Kualitas Data | Kemudahan Akses Data (Portal Terbuka) | - | `siap` | Pastikan 23/23 OPD aktif merilis di Bank Oneda tanpa broken link. |
| `20402` | Kualitas Data | Ketersediaan Media & Format Penyajian | - | `siap` | Sediakan format machine-readable (CSV/JSON) berdampingan dengan infografis/narasi. |
| `20403` | Kualitas Data | Kejelasan Metadata & Panduan Baca | - | `siap` | Isi Bagian Pakar 6 dosier prioritas agar catatan metodologi terbaca jelas. |
| `20501` | Kualitas Data | Keterbandingan Data | Ya | `siap` | Sajikan seri minimal 3-5 tahun dan perbandingan antarkecamatan pada publikasi lokus. |
| `20502` | Kualitas Data | Konsistensi Statistik | Ya | `siap` | Lampirkan berita acara uji konsistensi (DOC-21, DOC-26, DOC-27) setiap rilis. |
| `30101` | Proses Bisnis | Pendefinisian Kebutuhan Statistik | - | `siap` | Dokumentasikan KAK kegiatan statistik sektoral BPKAD & DPMPTSP-UKM. |
| `30102` | Proses Bisnis | Desain Pengumpulan & Instrumen | - | `siap` | Ajukan rekomendasi kegiatan statistik di ROMANTIK sebelum pengumpulan data. |
| `30103` | Proses Bisnis | Desain Pengolahan & Validasi | - | `siap` | Dokumentasikan aturan validasi otomatis (shift-left ingest_guard) di SOP pengolahan. |
| `30201` | Proses Bisnis | Pembangunan Instrumen & Alur Kerja | - | `siap` | Gunakan templat tidy-data baku agar tidak terjadi header ganda. |
| `30202` | Proses Bisnis | Pengumpulan Data Lapangan / Kompilasi | - | `siap` | Catat tanggal terima & verifikasi data dari unit pelaksana (kecamatan/puskesmas). |
| `30301` | Proses Bisnis | Pengolahan & Integrasi Data | - | `siap` | Simpan log pembersihan anomali (mis. perbaikan titik ribuan & deduplikasi). |
| `30302` | Proses Bisnis | Analisis Data | Ya | `siap` | Lampirkan narasi tren, selisih RPJMD, & catatan ketidakpastian pada tiap rilis OPD. |
| `30401` | Proses Bisnis | Diseminasi Produk Statistik | - | `siap` | Publikasikan ringkasan eksekutif bersamaan dengan tabel data mentah. |
| `30402` | Proses Bisnis | Evaluasi Penyelenggaraan Kegiatan | - | `siap` | Lakukan evaluasi pasca-rilis menggunakan closed-loop-ledger (PH-0036D). |
| `40101` | Kelembagaan | Jaminan Transparansi Informasi Statistik | - | `siap` | Publikasikan metodologi dan kebijakan revisi di portal Bank Oneda. |
| `40102` | Kelembagaan | Netralitas & Objektivitas Metodologi | Ya | `belum` | Tandatangani pakta netralitas metodologi di KAK OPD lokus. |
| `40103` | Kelembagaan | Penjaminan Kualitas Data (Walidata) | Ya | `parsial` | Sahkan SOP Quality Gate Walidata Diskominfo & arsipkan log verifikasi. |
| `40104` | Kelembagaan | Kerahasiaan Data Individu (UU 16/1997 & UU PDP) | - | `siap` | Pertahankan blokir PII/BNBA otomatis (DOC-04) & uji small-cell suppression k>=5. |
| `40201` | Kelembagaan | Pemenuhan SDM Fungsional Statistisi/Prakom | - | `siap` | Operasionalkan pola Hub-and-Spoke BPS + Prakom/Statistisi Diskominfo (PH-0019Y). |
| `40202` | Kelembagaan | Peningkatan Kompetensi SDM OPD | - | `siap` | Arsipkan daftar hadir, materi, dan notula pembinaan statistik sektoral 2027. |
| `40203` | Kelembagaan | Organisasi & Tata Kerja Walidata/Produsen | - | `siap` | Perbarui SK Tim SDI / Walidata Pendukung bila ada mutasi pejabat. |
| `40204` | Kelembagaan | Koordinasi Forum Satu Data Daerah | - | `siap` | Sajikan scorecard OPD pada jadwal Forum SDI rutin. |
| `50101` | SSN | Pemanfaatan Data Statistik untuk Perencanaan (RPJMD/RKPD) | - | `siap` | Lampirkan lintasan 26 target RPJMD ke dokumen RKPD 2027 & LKPJ. |
| `50102` | SSN | Pemanfaatan Data Statistik untuk Evaluasi Kebijakan | - | `siap` | Catat minimal 3 pemakaian nyata lembar bahan di rapat pimpinan/TPID. |
| `50103` | SSN | Sosialisasi & Literasi Statistik | Ya | `siap` | Gunakan deck 1-klik dalam sesi literasi statistik OPD & narasumber. |
| `50201` | SSN | Penyelenggaraan Rekomendasi Statistik (ROMANTIK) | - | `siap` | Daftarkan kegiatan statistik baru BPKAD & DPMPTSP-UKM di ROMANTIK. |
| `50202` | SSN | Pembinaan Statistik Sektoral Berkelanjutan | - | `siap` | Terbitkan Kalender Pembinaan PSS 2027 (PH-0053). |
| `50301` | SSN | Rencana Aksi Satu Data Indonesia Daerah | Ya | `siap` | Ajukan draf Rencana Aksi SDI 2027-2029 sebelum 31 Des 2026 (T-25). |
| `50302` | SSN | Kolaborasi Lintas Tingkat (Desa Cantik & Provinsi) | - | `siap` | Perluas integrasi profil 67 desa & 4 Desa Cantik dalam siklus RKPD. |
