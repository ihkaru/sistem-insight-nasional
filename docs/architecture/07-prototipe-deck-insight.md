# Prototipe Deck Insight: Uji Rantai Sebab Lewat Satu Berkas Presentasi

Dokumen ini adalah spesifikasi prototipe web yang langsung terbuka sebagai presentasi. Tujuannya menguji **rantai sebab** yang belum terbukti di [`06-arah-tujuan-dan-penarikan-mundur.md`](06-arah-tujuan-dan-penarikan-mundur.md): bila pimpinan menilai insight berbasis data makro, sektoral, dan kerangka mikro masuk akal dan bermanfaat (*sejahtera tidak hanya di angka makro, tapi terasa secara mikro*), barulah perbaikan dari hulu (bukti dukung tahun 2026 dan 2027 untuk **EPSS 2028**) dikerjakan lebih agresif secara *low-cost, high-impact*.

**Label bukti:** `[data publik]` dari BPS WebAPI atau portal Satu Data Mempawah, diambil dan disimpan di repo. `[praktisi]` pernyataan arsitek. `[hipotesis]` dugaan yang belum diuji. Setiap angka di deck dibangkitkan dari [`deck-model.json`](../references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json) oleh kode. Tidak ada angka yang diketik tangan.

## 1. Pertanyaan yang Diuji

1. Apakah pemakai awal menilai isi deck **masuk akal**?
2. Apakah mereka menilai deck **bermanfaat** untuk pekerjaan mereka (menjelaskan indikator di forum, menimbang arah target)?
3. Bagian mana yang paling sering diminta tambahan?

Jawaban dicatat lewat kartu reaksi di slide terakhir (tersimpan hanya di peramban, tanpa server) dan dipindahkan manusia ke [`peta-sponsor-menurut-peran.md`](../references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md). Ini adalah uji asumsi `A1` pada dokumen 06.

## 2. Pemakai dan Pemakaian

| Tahap | Pemakai | Pemakaian | Status |
|---|---|---|---|
| Awal | Kepala BPS Mempawah atau wakil yang diundang sebagai narasumber | Menjelaskan indikator strategis daerah: mengapa bergerak, apa yang belum diketahui, dan usulan memindahkan fokus target (misalnya ke pekerja formal) | Dirancang |
| Berikutnya | Pengambil kebijakan di pemda | Menimbang target dan program | Belum terfokus siapanya |
| Kemudian | Publik | Penjelasan indikator | Belum terfokus. Butuh gerbang kesiapan rilis (`PH-0036C`) |

Lokus prioritas: **BPKAD** (keuangan daerah) dan **DPMPTSP-UKM** (perizinan, investasi, usaha). Keduanya EPSS 2028.

## 3. Tiga Lapis Data dan Apa yang Benar-benar Ada

| Lapis | Sumber | Yang ada di deck | Yang tidak ada (dikatakan terang-terangan) |
|---|---|---|---|
| Makro | BPS WebAPI domain 6104 `[data publik]` | Kemiskinan, TPT, IPM sampai 2025. Gini sampai 2024. Pertumbuhan ekonomi sampai 2023. TPAK sampai 2025. Peringkat 14 kab/kota Kalbar | Angka Gini 2025 dan pertumbuhan 2024–2025 pada tabel kabupaten. Galat relatif (RSE) tingkat kabupaten. Seri pekerja formal (hanya 2023) |
| Sektoral | Portal Satu Data Mempawah `[data publik]` | BPKAD: pendapatan dan belanja 2020–2022. DPMPTSP-UKM: NIB 2021–2023, target dan capaian investasi 2019. Kemutakhiran seluruh dataset kedua OPD | Realisasi keuangan 2023 sampai 2025. NIB dan investasi 2024–2025 |
| Mikro | SE2026 dan DTSEN, zona internal BPS | Slot **terkunci** berisi tiga pertanyaan yang akan dijawab. Tanpa angka | Seluruh angkanya, sampai ada agregat berbatas sel minimum yang disetujui |

Fakta yang menonjol saat pengambilan data: **tabel BPS untuk kabupaten tertinggal dari data OPD pada beberapa topik** (pendapatan daerah dan investasi pada BPS berhenti 2020), dan **data OPD lokus tertinggal 1 sampai 4 tahun** dari 2026. Itu sendiri temuan untuk bukti dukung EPSS (aktualitas dan ketepatan waktu).

## 4. Aturan Kejujuran Deck

1. Satu angka, satu sumber, satu tanggal ambil, tampil di slide yang memuatnya.
2. **Tidak ada klaim sebab.** Penyebab penurunan atau kenaikan ditampilkan sebagai dua atau lebih bacaan `[hipotesis]` beserta bukti yang diperlukan untuk memilih.
3. Perubahan terbesar dalam seri diberi penanda "terbesar ke-k dari n perubahan" dan peringatan agar RSE diperiksa lebih dulu. Heuristik ini **bukan** uji signifikansi.
4. Klaim praktisi (**EPSS 2024**: IPS `2,79` peringkat 1 se-Kalbar menjadi **EPSS 2026 final**: IPS `2,90` peringkat 8) diberi label `[praktisi]`. Skor arsip tahap pleno provinsi EPSS 2026 (`2,558`) ditampilkan terpisah karena perubahan per indikator belum direkonsiliasi (`PH-0019T`).
5. Mikrodata tidak pernah masuk deck. Slot mikro berstatus terkunci.
6. Status target memakai bahasa netral: "memenuhi target 2025", "belum memenuhi", "belum ada data 2025". Warna tidak menjadi satu-satunya pembawa makna.

## 5. Rencana Slide (14 slide, sekitar 20 menit)

Gaya: **Swiss International (瑞士国际主义 pada sumbernya)**, tema terang `safety-orange`. Alasan: konten berupa data dan perbandingan, tema terang terbaca di proyektor, dan aksen oranye hanya dipakai untuk "yang perlu perhatian atau belum diketahui", bukan hijau atau merah. Mode Swiss terkunci pada 22 tata letak terdaftar.

| # | Tata letak | Isi | Sumber di model |
|---|---|---|---|
| 1 | S01 Cover | Judul, status prototipe, tanggal ambil data | `meta` |
| 2 | S15 Matrix + Hero Stat | Papan status lima indikator RPJMD yang punya data, angka besar jumlah yang memenuhi target 2025 | `indicators[].status` |
| 3 | S07 H-Bar | Peringkat Mempawah di 14 kab/kota untuk tiap indikator | `indicators[].rank` |
| 4 | S02 Vertical Timeline + KPI | TPT 2019–2025: turun 2,04 poin pada 2025, TPAK turun | `indicators[tpt,tpak]` |
| 5 | S08 Duo Compare | Dua bacaan penurunan TPT dan bukti yang diperlukan untuk memilih | `indicators[tpt].change`, `workforce` |
| 6 | S20 Stacked KPI Ledger | Usulan mengalihkan fokus ke pekerja formal: apa yang ada (2023) dan yang harus dicari | `workforce` |
| 7 | S12 Manifesto + Ink Banner | Tiga pesan yang bisa dibawa ke forum | turunan slide 2 sampai 6 |
| 8 | S06 KPI Tower | BPKAD: pangsa PAD, realisasi PAD, realisasi belanja modal, belanja tak terduga | `bpkad.years` |
| 9 | S21 Tech Spec Sheet | BPKAD: mutu dan kemutakhiran data (header, judul, uji konsistensi, selisih BPS) | `bpkad`, `freshness` |
| 10 | S16 Multi-card Brief | DPMPTSP-UKM: NIB per tahun, lonjakan Juli 2023, investasi berisiko salah baca | `dpmptsp`, `freshness` |
| 11 | S05 Three Layers | Makro, sektoral, mikro: yang ada dan yang terkunci | `microSlot` |
| 12 | S18 Why Now | EPSS: hasil terbaru, target 2028, dan mengapa bukti dukung 2026 dan 2027 | `epss` |
| 13 | S11 Horizontal Timeline | Langkah sampai EPSS 2028 dengan tenggat terverifikasi | [`kalender-tenggat.md`](../references/00-index/kalender-tenggat.md) |
| 14 | S10 Split Closing | Tiga pertanyaan uji dan kartu reaksi lokal | konstan |

Catatan penyaji ditulis per slide (tujuan, poin bicara, transisi, menit) tanpa naskah penuh.

## 6. Hosting

Berkas tunggal tanpa server, jadi cukup diserahkan sebagai berkas statis. Rencana hosting publik: **GitHub Pages** dari hasil `bun run deck:build`. Alur publikasi sengaja manual (`workflow_dispatch`) dan tidak aktif otomatis, karena menayangkan deck ke URL publik adalah keputusan arsitek. Coolify hanya diperlukan bila nanti ada backend, misalnya untuk menyimpan kartu reaksi di server.

### Lisensi templat

Templat presentasi berasal dari skill `guizang-ppt-skill` (fork `ihkaru` dari `op7418`), berlisensi **GNU AGPL-3.0**. Templat disalin ke folder vendor di dalam slice agar build mandiri, dan berkas hasil build memuat kode templat itu. Repo ini belum memiliki berkas lisensi sendiri. Konsekuensi untuk menayangkan deck ke URL publik dan untuk kebijakan lisensi repo adalah keputusan arsitek (`PH-0019X`). Kode renderer dan analisis buatan repo ini terpisah dari folder vendor.

## 7. Penjagaan

| Penjaga | Memastikan |
|---|---|
| `deck-model-freshness` | `deck-model.json` sama dengan hasil hitung dari snapshot, tabel RPJMD, dan fakta EPSS |
| `deck-html-freshness` | `index.html` sama dengan hasil render dari model |
| Uji `bun test` | Analisis, pengambilan data (tanpa jaringan), dan penyaji slide |
| Pemeriksa deck Swiss | Struktur tata letak, batas tampil, dan mode penyaji |

## 8. Kriteria Berhasil dan Gagal

- **Berhasil:** minimal dua pemakai awal berbeda memberi reaksi `tertarik` atau `minta tambahan`, dan minimal satu menggunakan deck atau bagiannya di forum nyata sebelum akhir Januari 2027.
- **Gagal:** tiga kesempatan berturut-turut tanpa tanggapan, atau penilaian "tidak masuk akal" dengan alasan yang menunjuk kesalahan data. Kesalahan data diperbaiki lebih dulu. Bila yang gagal adalah kebergunaan, bentuk deck diubah bersama pemakai sebelum bagian hulu dikerjakan.
