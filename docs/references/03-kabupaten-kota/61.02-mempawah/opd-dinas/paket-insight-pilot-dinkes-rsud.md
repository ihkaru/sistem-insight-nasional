# Draf Paket Pilot Insight #3 — Dinkes-PPKB & RSUD dr. Rubini (UHH, Stunting, & Konsistensi K1/K4/BOR-BTO)

> **Tanggal:** `2026-12-06` | **Mode Epistemik:** `T1_DESKRIPTIF_TANPA_KLAIM_SEBAB` | **Audiens:** `dinkes`

## 1. Temuan Utama Berbasis Bukti

- PDRB Kabupaten Mempawah 2026 Triwulan I: ADHB Rp 3604.96 miliar, ADHK Rp 1770.29 miliar, tumbuh 8.25% (y-on-y) — tertinggi ke-2 se-Kalimantan Barat.
- Indeks Pembangunan Manusia (LF SP2020) (2026): 71.49 Indeks [Sumber: BPS WebAPI (bps.ipm, seri LF SP2020) via sin live DB].
- miskin (2025): 4.49 % [Sumber: BPS WebAPI (bps.miskin) via sin live DB].
- Tingkat Pengangguran Terbuka (TPT) (2026): 4.3 % [Sumber: BPS WebAPI (bps.tpt) via sin live DB].
- Data Capaian IKLH Per tahun (2025): 67.3 Indeks [Sumber: DSSD SIPD e-Walidata (dssd.2.11.000004 IKLH) via sin live DB].
- Realisasi Investasi Proyek Penanaman Modal Dalam Negeri (PMDN) Menurut Kabupaten/Kota (2025): 4.088 triliun rupiah (PMDN; belum termasuk PMA USD) [Sumber: BPS Prov. Kalbar (bps.6100.v243 PMDN) via sin live DB].
- Hasil Evaluasi Reformasi Birokrasi Pemerintah Kabupaten Mempawah (2025): 73.02 Indeks [Sumber: Bank Oneda (Setda Mempawah) via sin live DB].
- Indeks SPBE (2025): 2.89 Indeks [Sumber: Bank Oneda (Diskominfo Mempawah) via sin live DB].
- Konsentrasi klaster usaha mikro tertinggi (Wilkerstat 2026_1): Jungkat (Jongkat: 1.821 usaha), Sungai Pinyuh (Sungai Pinyuh: 1.694 usaha), Wajok Hulu (Jongkat: 1.649 usaha).

## 2. Rekomendasi Aksi Operasional

1. Publikasikan angka Prevalensi Stunting resmi (rpjmd.10) & rasio kunjungan K1/K4 (invarian logis K4 <= K1) pada Bank Oneda beserta catatan metodologi (EPSS 20502).
2. Sandingkan capaian UHH Mempawah 2026 (75,13 tahun) dan kontraksi PDRB sektor Jasa Kesehatan TW I 2026 (-4,69% y-on-y) untuk evaluasi layanan puskesmas & RSUD dr. Rubini (BOR/BTO Permenkes 1171/2011).
3. Jalankan `bun run release:gate` sebelum publikasi 121+ dataset kesehatan agar tidak ada kolom persentase >100% atau titik ribuan terpotong.

## 3. Batasan Metodologi & Pagar Kejujuran

- Validasi otomatis basis data sentral: 29/29 gate Eurostat/DQAF lulus (269.047 observasi aktif).
- Status konteks pakar: baru 0/26 dosier terisi — seluruh narasi dibatasi deskriptif (tren & selisih target) tanpa klaim sebab-akibat program tertentu.
- Seluruh keluaran bebas data individu/BNBA (UU 16/1997 & UU 27/2022 PDP).

## 4. Lampiran Otomatis Bukti Dukung EPSS / GSBPM

- 20201 (Penilaian Akurasi Data): Seluruh angka ditarik dari basis data sentral yang lolos 29 gate kualitas & guard ingest deterministik.
- 20501 (Keterbandingan Data): Basis harga (ADHB/ADHK) dan basis pertumbuhan (y-on-y) dipisahkan secara kanonis menggunakan faset SDMX 3.0.
- 20502 (Konsistensi Statistik): Angka PDRB triwulanan telah diuji deflator dan konsistensi antar-sumber Provinsi vs Kabupaten.
- 30302 (Analisis Data): Menyajikan narasi tren, posisi terhadap target RPJMD 2025-2029, dan implikasi aksi operasional (bukan tabel buta).
