# Simulasi Kering Respons Cepat T1 (<12 Jam) — PDRB TW I 2026, Struktur Sektoral, TPT, TPAK, & Kemiskinan Mempawah

> **Status:** `pra-kerja otonom [AGENT]` untuk latihan simulasi **`PH-0041D`** (`[HYBRID]` — menunggu uji waktu riil & tanda tangan BPS Mempawah + konfirmasi OPD pengampu).
> **Mode Epistemik:** `T1_DESKRIPTIF_TANPA_KLAIM_SEBAB` (`RISK-07` / `EA-10` — 0/26 dosier indikator terisi oleh pakar).
> **Tanggal Pembuatan:** `2026-12-06` | **Jalur Data:** Basis data sentral `sin` (`29/29` gate Eurostat/DQAF PASS, `269.047` observasi aktif, faset SDMX 3.0).

---

## Ringkasan Skenario Latihan (`PH-0041D`)

- **Pertanyaan Eksekutif (Simulasi Rapat Mendadak Pimpinan):**
  *"Ekonomi Kabupaten Mempawah Triwulan I 2026 tumbuh 8,25% (tertinggi ke-2 se-Kalimantan Barat). Sektor apa yang menggerakkan angka tersebut, bagaimana posisinya terhadap target RPJMD 2025–2029, serta bagaimana kondisi pengangguran (TPT/TPAK) dan kemiskinan yang menyertainya?"*
- **Tingkat Respons:** **T1 Kilat** (target desain `<= 12 jam`; fase `[AGENT]` penarikan data, verifikasi kualitas, hitung selisih target, dan penyusunan 1 halaman + 5 slide selesai dalam `< 15 menit`, menyisakan anggaran waktu penuh untuk verifikasi substansi pakar BPS & konfirmasi program OPD pada jam `H+3` sampai `H+9`).

---

## Jawaban Satu Halaman (Format Standar Protokol 12 Jam)

### 1. Angkanya (Dengan Sumber, Basis Harga, & Periode)

| Indikator | Periode | Nilai Mempawah | Pembanding / Konteks | Sumber & ID Kanonis | Status Kualitas (`sin`) |
|---|---|---:|---|---|---|
| **PDRB ADHB Triwulanan** | 2026 TW I | **Rp 3.604,96 miliar** | Prov. Kalbar: Rp 86.780,77 miliar | BPS WebAPI (`bps.pdrb_adhb_tw`, faset `price_basis=ADHB`) | Bersih (`flags=[]`) |
| **PDRB ADHK 2010 Triwulanan** | 2026 TW I | **Rp 1.770,29 miliar** | Prov. Kalbar: Rp 44.212,56 miliar | BPS WebAPI (`bps.pdrb_adhk_tw`, faset `price_basis=ADHK`, `base_year=2010`) | Bersih (`flags=[]`) |
| **Laju Pertumbuhan PDRB (y-on-y)** | 2026 TW I | **+8,25%** | Peringkat **#2 se-Kalbar** (di bawah Ketapang `+8,61%`; di atas Prov. Kalbar `+6,14%` & Singkawang `+7,09%`) | BPS WebAPI (`bps.pdrb_yoy_tw`, faset `growth_basis=yoy`) | Bersih (`flags=[]`) |
| **Laju Pertumbuhan Ekonomi Tahunan (`rpjmd.21`)** | 2025 | **+8,24%** | 2023: `5,09%` -> 2024: `6,62%` -> 2025: `8,24%` | BPS WebAPI (`bps.lpe`, `6100:459`) | `panel_attrition_partial_release` |
| **Tingkat Pengangguran Terbuka / TPT (`rpjmd.26`)** | 2026 | **4,30%** | 2023: `7,33%` -> 2024: `6,78%` -> 2025: `4,74%` -> 2026: `4,30%` | BPS WebAPI Sakernas (`bps.tpt`, `6100:51`) | `panel_attrition_partial_release` |
| **Tingkat Partisipasi Angkatan Kerja (TPAK)** | 2026 | **69,03%** | Turun dibanding 2024 (`73,07%`) | BPS WebAPI Sakernas (`bps.tpak`) | `panel_attrition_partial_release` |
| **Persentase Penduduk Miskin (`rpjmd.25`)** | 2025 / 2026* | **4,49%** (2025) / **4,01%** (snapshot 2026*) | 2023: `5,21%` -> 2024: `4,83%` -> 2025: `4,49%` | BPS WebAPI Susenas (`bps.miskin`, `6100:40`) | 2025 bersih (`flags=[]`) |
| **Rasio Gini Pengeluaran (`rpjmd.22`)** | 2025 | **0,257** | 2023: `0,291` -> 2024: `0,254` -> 2025: `0,257` | BPS WebAPI Susenas (`bps.gini`, `6100:41`) | `panel_attrition_partial_release` |

**Rincian Pertumbuhan Sektoral PDRB Mempawah 2026 TW I (y-on-y, `bps.6104.v656`):**
- **Penggerak Tertinggi:** `C. Industri Pengolahan (+41,08%)`, `H. Transportasi & Pergudangan (+14,23%)`, `A. Pertanian, Kehutanan, & Perikanan (+13,20%)`, `E. Pengadaan Air & Pengelolaan Sampah (+12,98%)`, `D. Pengadaan Listrik & Gas (+10,92%)`, `I. Penyediaan Akomodasi & Makan Minum (+9,37%)`.
- **Sektor Terkontraksi:** `F. Konstruksi (-56,08%)`, `Q. Jasa Kesehatan & Kegiatan Sosial (-4,69%)`, `B. Pertambangan & Penggalian (-1,91%)`.

### 2. Terhadap Target (RPJMD 2025–2029 Tabel 3.3)

| Indikator (`rpjmd_id`) | Target 2025 | Realisasi 2025 | Target 2026 | Capaian Terkini | Target 2029 / 2030 | Posisi Deskriptif |
|---|---:|---:|---:|---:|---:|---|
| Pertumbuhan Ekonomi (`rpjmd.21`) | `6,65–6,87%` | `8,24%` | `6,70–7,08%` | `8,25%` *(TW I 2026 y-on-y)* | `7,10–8,00%` / `7,25–8,25%` | Melampaui batas atas rentang target tahunan 2025 (`+1,37` pp) dan 2026 (`+1,17` pp); perlu dijaga hingga TW IV 2026. |
| Tingkat Kemiskinan (`rpjmd.25`) | `4,80%` | `4,49%` | `4,77%` | `4,01%` *(snapshot 2026)* | `4,68%` / `4,65%` | Lebih rendah (lebih baik) dari target 2025 (`-0,31` pp) maupun 2026 (`-0,76` pp). |
| TPT (`rpjmd.26`) | `6,57%` | `4,74%` | `6,42%` | `4,30%` *(2026)* | `6,26%` / `6,16%` | Lebih rendah (lebih baik) dari target 2025 (`-1,83` pp) maupun 2026 (`-2,12` pp). |

### 3. Seberapa Pasti (Guardrail Statistik & Peringatan Kualitas)

- **PDRB TW I 2026 (Keandalan A untuk deskripsi agregat, catatan revisi terbuka):** Seluruh 14 kab/kota + Provinsi Kalbar tersedia lengkap tanpa `flags` pada periode 2026 TW I dan basis harga ADHB/ADHK terpisah kanonis. Namun, angka PDRB triwulanan bersifat **sementara/sangat sementara** (`revision_vintage_asymmetry` terdeteksi pada revisi 2025 TW IV) sehingga masih dapat mengalami pemutakhiran pada rilis triwulan berikutnya.
- **TPT, TPAK, & IPM 2026 (Blokir Peringkat Lintas Wilayah oleh `statistical-guardrails`):** Periode 2026 memiliki flag **`panel_attrition_partial_release`** (cakupan kab/kota pada tabel 2026 belum genap 15 wilayah se-Kalbar). Oleh karena itu, **dilarang membuat peringkat kab/kota tahun 2026 untuk TPT/TPAK/IPM** hingga rilis penuh se-Kalbar terbit.
- **Ketidakpastian Sampling Survei (Susenas/Sakernas):** TPT, TPAK, Kemiskinan, dan Rasio Gini berasal dari survei sampel. Perubahan kecil tahun-ke-tahun (mis. Gini `0,254` ke `0,257`, selisih `+0,003`) **belum dapat dibedakan dari fluktuasi sampling** tanpa konfirmasi RSE resmi dari BPS Kabupaten Mempawah.

### 4. Apa yang Memengaruhi *(Fakta vs Hipotesis — Wajib Dikonfirmasi Pakar BPS & OPD)*

- **Fakta Deskriptif:** Lonjakan pertumbuhan TW I 2026 (`+8,25%`) secara aritmetis ditopang ekspansi tajam kategori `C. Industri Pengolahan (+41,08%)`, diikuti `H. Transportasi (+14,23%)` dan `A. Pertanian (+13,20%)`, sementara `F. Konstruksi (-56,08%)` mengalami kontraksi tajam pasca-puncak pekerjaan fisik sebelumnya. Secara bersamaan, TPT turun ke `4,30%`, tetapi **TPAK juga turun ke `69,03%`** dibanding `73,07%` (2024).
- **Hipotesis (BELUM TERUJI KAUSALITAS — `RISK-07`):**
  1. `[HIPOTESIS]` Lonjakan Industri Pengolahan (`+41,08%`) dan kontraksi Konstruksi (`-56,08%`) mencerminkan peralihan fase proyek industri strategis (dari tahap konstruksi fisik menuju tahap operasi/produksi).
  2. `[HIPOTESIS]` Penurunan TPT bersamaan dengan penurunan TPAK (`69,03%`) perlu dicek apakah sebagian penduduk usia kerja berpindah menjadi bukan angkatan kerja (*discouraged worker*/mengurus rumah tangga/sekolah), bukan semata-mata terserap seluruhnya ke sektor industri formal.
  3. `[HIPOTESIS]` Tidak ada dasar bukti pada tahap T1 untuk mengklaim bahwa program OPD tertentu atau satu proyek investasi secara langsung menyebabkan penurunan kemiskinan `4,49% -> 4,01%`.

### 5. Yang Sudah Dilakukan *(Slot Konfirmasi OPD — Diisi pada Jam `H+3..H+5`)*

- `[MENUNGGU KONFIRMASI HUMAN — Disperindagnaker]`: Realisasi pelatihan vokasi, pencocokan pencari kerja kartu AK-1 (`SDSN [10210029]`), dan penyerapan tenaga kerja lokal pada industri pengolahan & pelabuhan.
- `[MENUNGGU KONFIRMASI HUMAN — Dinsos P3APMPD & Bapperida]`: Cakupan pemadanan keluarga rentan/desil 1–2 pada DTSEN dan keterpaduan intervensi perlindungan sosial lintas desa.
- `[MENUNGGU KONFIRMASI HUMAN — DPMPTSPKUKM]`: Realisasi PMDN (`Rp 4,088 T` pada 2025) & pemisahan pelaporan PMA (USD) serta profil tenaga kerja yang dilaporkan dalam LKPM.

### 6. Rekomendasi Aksi Operasional (Tanpa Mengambil Keputusan Nilai Pimpinan)

1. **Verifikasi Komposisi Tenaga Kerja TPT vs TPAK *(Pemilik: BPS Mempawah & Disperindagnaker)*:** Sebelum rapat RKPD/LKPJ, pisahkan penurunan TPT (`4,30%`) berdasarkan status pekerjaan formal/informal dan perubahan jumlah bukan angkatan kerja agar kebijakan pelatihan tepat sasaran bagi pekerja pasca-kontraksi Konstruksi (`-56,08%`).
2. **Sandingkan Pengawasan Sektor Terkontraksi & Inklusivitas Desa *(Pemilik: Bapperida & Dinkes/Dinsos)*:** Pantau implikasi kontraksi `F. Konstruksi (-56,08%)` dan `Q. Jasa Kesehatan (-4,69%)` pada indikator lapangan (penyerapan upah harian & layanan puskesmas/RSUD) sembari menjaga fokus pada 4 Desa Cantik dan klaster usaha mikro (`Wilkerstat 2026_1`).
3. **Jadwalkan Telaah T3 Jika Pimpinan Meminta Uji Dampak Investasi *(Pemilik: BPS Mempawah + Tim Analis)*:** Apabila pimpinan meminta jawaban sebab-akibat dampak industri/pelabuhan terhadap pengangguran & kemiskinan, eskalasikan ke jalur **T3 (10 hari kerja)** dengan desain pra-registrasi pembanding wilayah (*Difference-in-Differences* / *Synthetic Control*) sesuai protokol `RISK-07`.

### 7. Yang Belum Diketahui (Dinyatakan Eksplisit)

1. **RSE (Galat Relatif) Resmi Sakernas & Susenas 2025/2026** tingkat Kabupaten Mempawah belum tersedia dalam basis data otomatis `sin`, sehingga signifikansi statistik perubahan antar-tahun belum dapat dipastikan.
2. **Kontribusi (*sources of growth*) per 17 lapangan usaha** dalam poin persentase terhadap `+8,25%` memerlukan bobot pangsa ADHK 2010 TW I 2025 (saat ini yang ditarik baru laju pertumbuhan y-on-y per sektor dari `bps.6104.v656`).
3. **Peringkat lengkap TPT, TPAK, dan IPM 2026 se-Kalimantan Barat** belum dapat disusun sampai seluruh 14 kab/kota + provinsi merilis data penuh tahun 2026.
4. **Isi 6 dosier indikator gelombang pertama** masih berstatus `kerangka` (`0/26` terisi oleh pakar BPS & OPD).

---

## Kerangka 5 Slide Eksekutif (Siap Paparan Layar)

1. **Slide 1 — Jawaban 1 Kalimat & Angka Kunci:** Mempawah tumbuh **+8,25% (y-on-y)** pada TW I 2026 (#2 Kalbar; ADHB Rp 3.604,96 M, ADHK Rp 1.770,29 M), seiring TPT **4,30%** (2026) dan kemiskinan **4,49%** (2025; snapshot 2026 **4,01%**).
2. **Slide 2 — Posisi Terhadap Target RPJMD 2025–2029:** Ketiga indikator makro (`rpjmd.21`, `rpjmd.25`, `rpjmd.26`) saat ini berada di posisi lebih baik dari target 2025–2026, namun struktur sektor sangat timpang (`Industri +41,08%` vs `Konstruksi -56,08%`).
3. **Slide 3 — Seberapa Pasti Angkanya:** PDRB TW I 2026 bersifat sementara (terbuka untuk revisi); TPT/TPAK 2026 ber-flag `panel_attrition_partial_release` (tidak boleh diperingkat lintas kab/kota) dan RSE survei belum masuk.
4. **Slide 4 — Pola Fakta vs Hipotesis & Konfirmasi OPD:** Fakta pergeseran dari Konstruksi ke Industri + penurunan TPAK (`69,03%`); seluruh penjelasan sebab-akibat diberi label `[HIPOTESIS]` dan menunggu konfirmasi Disperindagnaker, Dinsos, serta DPMPTSPKUKM.
5. **Slide 5 — Rekomendasi & Yang Belum Diketahui:** Cek transisi pekerja pasca-konstruksi (TPT vs TPAK), pantau kontraksi Jasa Kesehatan (`-4,69%`), dan eskalasikan pertanyaan dampak investasi ke jalur T3 (10 hari kerja).

---

## Catatan Pengukuran Waktu Simulasi (`PH-0041D` Log)

| Tahap Protokol | Target Waktu | Status Pra-Kerja Otonom | Keterangan |
|---|---:|---|---|
| `H+0..H+1` Catat pertanyaan & buka dosier | 1 jam | Menunggu simulasi riil (`HUMAN`) | Draf pertanyaan & referensi 3 dosier (`21`, `25`, `26`) sudah disiapkan. |
| `H+1..H+3` Tarik data, validasi gate, hitung selisih target | 2 jam | **Selesai otomatis (`< 5 menit`)** | Ditarik dari `live-db-bridge.json` & `bps.6104.v656` dengan guard SDMX 3.0 & `29/29` doctor gate. |
| `H+3..H+5` Konfirmasi konteks OPD & isi dosier | 2 jam | **Menunggu `HUMAN`** | Slot konfirmasi Disperindagnaker, Dinsos, & DPMPTSPKUKM sudah terstruktur di Bagian 5. |
| `H+5..H+7` Susun 1 halaman + 5 slide + tandai hipotesis | 2 jam | **Selesai otomatis (`< 10 menit`)** | Dokumen ini beserta 5 slide & label `[HIPOTESIS]` / `RISK-07`. |
| `H+7..H+12` Tinjau kejujuran epistemik & kirim | 5 jam | **Menunggu `HUMAN`** | Tinjauan BPS Mempawah untuk menutup `PH-0041D` secara resmi. |
