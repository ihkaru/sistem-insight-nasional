---
name: sin-dataviz-editorial
description: Merancang dan merender visualisasi data statistik resmi (diagram batang horizontal, diverging bar, line chart multi-seri dengan garis pembanding/target RPJMD, dan grouped bar) secara deterministik sebagai SVG responsif bebas CDN untuk portal web `laravel-rust` (`sin-server`) dan mode deck 1-klik, lengkap dengan kejujuran ketidakpastian (`EA-04`/`RISK-07`), pemisahan basis harga `SDMX 3.0`, dan privasi `EA-02`.
---

# SIN DataViz Editorial — Visualisasi Statistik Resmi & Kebijakan Publik

Skill ini disesuaikan khusus (*tailored*) untuk ekosistem **Sistem Insight Nasional** (BPS Kabupaten Mempawah, Pemda, OPD, dan Desa Cantik), memadukan praktik terbaik **FT Visual Vocabulary**, **Our World in Data (OWID)**, **Edward Tufte** (*data-ink ratio*), serta standar kejujuran statistik resmi (`EA-02`, `EA-04`, `RISK-07`, `SDMX 3.0`).

---

## 1. Matriks Pemilihan Grafik (FT Visual Vocabulary → Konteks Mempawah)

Jangan memilih grafik karena selera estetika; pilih berdasarkan **hubungan data** yang ingin dipahami pembaca:

| Hubungan Data | Jenis Grafik Wajib | Contoh Nyata Mempawah | Aturan Desain Keras |
|---|---|---|---|
| **Peringkat & Besaran (*Ranking / Magnitude*)** | **Diagram Batang Horizontal (*Horizontal Bar Chart*)** | PDRB TW I 2026 14 Kab/Kota Kalbar (`+8,61%` Ketapang, `+8,25%` Mempawah) vs garis rata-rata Provinsi (`+6,14%`); Profil usaha/KK 4 Desa Cantik. | Sumbu nilai **wajib mulai dari 0**; urutkan dari terbesar ke terkecil; beri label angka langsung di ujung batang; sorot Mempawah dengan warna primer (`#0E4D58` / `#B54524`). |
| **Kontraksi vs Ekspansi (*Deviation*)** | **Diagram Batang Divergen (*Diverging Bar Chart*)** | Pertumbuhan sektoral PDRB TW I 2026 (`C. Industri +41,08%` ke kanan vs `F. Konstruksi -56,08%` & `Q. Jasa Kesehatan -4,69%` ke kiri). | Garis nol (`0%`) tegas di tengah; warna positif (Teal `#0E4D58`) dan negatif (Terracotta `#B54524`) konsisten dan ramah buta warna. |
| **Tren Lintas Waktu (*Change over Time*)** | **Diagram Garis Multi-Seri (*Line Chart*)** | Tren TPT, Kemiskinan, & IPM Mempawah (`2020–2026`) dibandingkan garis pembanding Provinsi Kalbar & garis putus-putus **Target RPJMD 2026**; Tren PDRB triwulanan `2024-Q1..2026-Q2`. | Gunakan garis putus-putus (`stroke-dasharray`) untuk target/angka sementara; beri titik penanda (*node*) pada tiap tahun; label langsung di akhir garis agar mata tidak bolak-balik ke legenda. |
| **Perbandingan Dua Ukuran (*Budget vs Realization*)** | **Diagram Batang Berkelompok (*Grouped Bar*)** | Anggaran vs Realisasi Pendapatan & Belanja APBD Mempawah `2020–2026` (DJPK SIKD). | Maksimal 2 seri per kelompok; satuan disamakan (Miliar/Triliun Rp); sertakan catatan jika tahun berjalan belum selesai (`realisasi_berjalan`). |

**Larangan Keras (*Anti-Slop DataViz*):**
- Dilarang memakai *pie chart* (>3 kategori), *3D bar*, *dual-axis* dengan dua skala berbeda yang menipu, atau sumbu non-nol pada diagram batang.
- Dilarang mencampur `ADHB` dan `ADHK` pada satu seri garis pertumbuhan tanpa pemisahan faset `SDMX 3.0`.

---

## 2. Kejujuran Statistik Resmi & Ketidakpastian pada Visualisasi (`EA-04` & `RISK-07`)

Setiap grafik statistik resmi di web **WAJIB** memuat 3 elemen kejujuran:

1. **Pita Judul + Subjudul Penegas Basis (`SDMX 3.0`):** selalu tulis satuan, periode, dan basis ukur di subjudul (contoh: `Pertumbuhan y-on-y (%), ADHK 2010 · Sumber: BPS WebAPI`).
2. **Penanda Ketidakpastian / Rilis Parsial:**
   - Jika data memiliki `panel_attrition_partial_release` (mis. TPT/IPM 2026 yang baru terbit sebagian wilayah), grafik **dilarang** menampilkan peringkat lintas kabupaten/kota 2026 dan **wajib** menyertakan pita peringatan kuning berbahasa publik yang lugas (mis. *"Catatan Kualitas: Data 2026 baru terbit sebagian wilayah — peringkat antar-kabupaten/kota belum dapat disusun"*, tanpa menyebut nama flag teknis internal).
   - Angka survei (Susenas/Sakernas) menyertakan catatan ketidakpastian sampling bila perubahan antar-tahun kecil.
3. **Kaki Sitasi Permanen (*OWID Pattern*) Bebas Jargon Teknis:** setiap figur grafik ditutup dengan baris sumber resmi yang mudah dipahami pejabat/masyarakat (mis. `Sumber: BPS Kabupaten Mempawah (PDRB Lapangan Usaha ADHK 2010)` — jangan mencetak ID tabel mentah, nama file `.json`, atau nama CLI internal).

---

## 3. Arsitektur Render Web & Mode Deck 1-Klik (*Zero-CDN Inline SVG*)

1. **Render SVG Deterministik di Server Rust (`crates/sin-server/src/services/charts.rs`):**
   - Menghasilkan `<figure class="chart-figure">` berisi `<svg viewBox="0 0 720 H" role="img" aria-labelledby="...">` yang tajam di ponsel `360px`, laptop, proyektor 4K, dan cetak PDF.
   - Menggunakan variabel CSS `DESIGN.md` (`var(--brand-teal)`, `var(--accent-clay)`, `var(--ink-primary)`, `var(--border-rule)`) sehingga otomatis berubah halus antara Mode Terang (*Warm Paper*) dan Mode Gelap (*Projector Obsidian*).
   - Nol ketergantungan CDN JS eksternal -> tidak pernah gagal dimuat di jaringan kantor Pemda/Balai Desa yang lambat.
2. **Aksesibilitas & Dual-Mode (`Article` ↔ `Deck`):**
   - Setiap `<svg>` wajib memiliki `<title>` dan `<desc>` untuk pembaca layar serta `tabular-nums` untuk keterbacaan angka.
   - Di **Mode Artikel**, seluruh grafik tampil dalam galeri **"Visualisasi Data Utama"** tepat di atas narasi bagian.
   - Di **Mode Deck 1-Klik**, setiap grafik otomatis mendapat **slide visual tersendiri** (*Figure-First Slide*) sehingga presenter cukup menekan `→` untuk memaparkan grafik satu per satu di layar lebar.
