# Audit Teknis API SP2KP Kemendag & Mesin Analitik TPID (`harga` / `harga-front`)

Terakhir diverifikasi: `2026-12-04` (probe langsung ke `sp2kp.kemendag.go.id` & `api-sp2kp.kemendag.go.id`, serta inspeksi kode sumber `ihkaru/harga` & `ihkaru/harga-front`)

Dokumen ini memetakan anatomi API publik vs terproteksi **SP2KP Kementerian Perdagangan**, hasil uji tarik aktual untuk Kabupaten Mempawah (`Pasar Sebukit Rama`), serta arsitektur komponen **TPID Intelligence Core** pada repositori `harga` (`harga-api.dvlpid.my.id`) dan `harga-front` (`harga.dvlpid.my.id`).

---

## 1. Status Ketersediaan Layanan Saat Audit (`2026-12-04`)

| Sistem / Endpoint Dasar | Status Observasi Langsung | Keterangan Teknis |
|---|---|---|
| `https://sp2kp.kemendag.go.id/` | **Aktif (`HTTP 200`)** | Aplikasi SPA Nuxt 3 (*single-page application*). |
| `https://api-sp2kp.kemendag.go.id` | **Aktif (Kong Gateway `3.9.3`)** | Membuka sebagian endpoint master, transaksi harian, dan laporan publik tanpa autentikasi; mengunci endpoint wilayah/HNT/HET-HA tertentu dengan `HTTP 401` (`Invalid or expired token`). |
| `https://harga.dvlpid.my.id` / `https://harga-api.dvlpid.my.id` | **Degraded / Offline (`HTTP 503`)** | Mengembalikan `503 no available server` melalui Cloudflare saat dicek `2026-12-04`; kode sumber lengkap tetap tersedia di repositori `ihkaru/harga` & `ihkaru/harga-front` untuk diaktifkan/diadopsi kembali. |

---

## 2. Katalog Endpoint `api-sp2kp.kemendag.go.id` (Publik vs Terproteksi)

### A. Endpoint Publik (`HTTP 200 OK` — Tanpa Token)

| Endpoint | Skema & Volume Terverifikasi | Catatan Skema & Keterpakaian SDI |
|---|---|---|
| `GET /master/api/waktu-server` | Jam server ISO-8601 UTC | Sinkronisasi *cutoff* pelaporan harian 11.00 waktu setempat. |
| `GET /master/api/tipe-komoditas` | **5** tipe aktif | `(1)` Barang Kebutuhan Pokok, `(2)` Barang Penting, `(3)` Barang Pasar Induk, `(4)` Barang Retail, `(9)` Barang Kopti. |
| `GET /master/api/tipe-pasar` | **10** tipe pasar | Atribut `has_bapok`, `has_banting`, `is_induk` (Depo, Toko LPG, Pasar Tradisional, Toko Petani, Titik Banting, Pasar Induk, KOPTI, Retail Modern, Pasar Rakyat, Pasar Malam). |
| `GET /master/api/satuan` | **10** satuan | Referensi unit standar (`kg`, `liter`, `gram`, `ekor`, `bks`, dll.). |
| `GET /master/api/komoditas?take=500&skip=0` | **41** komoditas induk | Menyimpan `id`, `kode`, `kode_old`, `nama`, `tipe_komoditas_id`, `is_public`. |
| `GET /master/api/variant?take=500&skip=0` | **101** varian komoditas | **Kunci Interoperabilitas BPS:** memuat field `kode_kbki`, `nama_kbki_bps`, `coicop_7`, dan `coicop_10` beserta batas kewajaran `harga_min`, `harga_max`, `kenaikan_max`, `penurunan_max`. |
| `GET /master/api/pasar?kode_provinsi=61&take=100` | **33** pasar se-Kalbar | Titik pantau Kab. Mempawah (`kode_kab_kota=6102`): **`id=517`**, `kode=6102001`, **`Pasar Sebukit Rama Mempawah`**, koordinat `(0.363109, 108.96248)`, `tipe_pasar_id=8` (Pasar Rakyat), `is_nasional=true`, `is_ihk2019=false`, `is_ihk2024=false`. |
| `GET /trx/harga-harian` | Parameter: `skip`, `take`, `tanggal_start`, `tanggal_end`, `tipe_komoditas_id`, `pasar_id` | Mengembalikan harga harian per komoditas/varian, `jumlah_pedagang`, rincian responden `harga_harian_detail`, `pasokan`, serta 3 lapis bendera verifikasi (`status_verifikasi_1`, `status_verifikasi_2`, `status_verifikasi_3`). |
| `GET /report/api/average-price-public` | Rata-rata harian publik | Memuat perbandingan langsung `harga` (kab/kota), `harga_provinsi`, `harga_nasional`, dan `origin_app` / `data_origin`. |
| `GET /report/api/average-price-komoditas-public` | Agregat komoditas publik | Rekap lintas provinsi (`kode_provinsi`, `kode_kab_kota`, `komoditas_id`, `harga`, `harga_provinsi`, `harga_nasional`). |

### B. Endpoint Terproteksi (`HTTP 401 Unauthorized`)

Endpoint berikut mengembalikan `{"message":"Invalid or expired token"}` apabila dipanggil tanpa sesi/JWT SP2KP berwenang:
- `GET /public/api/pasar`
- `GET /master/api/provinsi` & `GET /master/api/kab-kota`
- `GET /report/api/average-price`, `GET /report/api/hnt`, & `GET /report/api/het-ha`

> [!WARNING]
> **Temuan Tata Kelola Privasi (`UU 27/2022` PDP):** Payload JSON pada endpoint publik `/report/api/average-price-public` dan `/trx/harga-harian` masih menyertakan objek internal seperti `creator`, `created_by_user`, dan `verifikasi_*_by_user` yang dapat berisi nama/surel/atribut petugas. Pipeline ingesti `sistem-insight-nasional` wajib membuang (*projection whitelist*) seluruh atribut akun personal petugas sebelum menyimpan atau mempublikasikan ulang data turunan.

### C. Sampel Empiris `Pasar Sebukit Rama Mempawah` (`pasar_id=517`, `2026-12-01` s.d. `2026-12-04`)

Uji tarik ke `/trx/harga-harian?skip=0&take=50&tanggal_start=2026-12-01&tanggal_end=2026-12-04&tipe_komoditas_id=1&pasar_id=517` menunjukkan pola pengawasan pasar aktif (`jumlah_pedagang: 3`, `status_verifikasi_1: "Y"`, `status_verifikasi_2: "Y"`) dan sinyal deviasi langsung terhadap aturan **Zona 2 HET / HAP**:

| Varian Komoditas | Harga Tercatat (Rp) | Acuan Regulasi Berlaku (Kalbar / Nasional) | Sinyal Kebijakan Awal |
|---|---:|---|---|
| **Beras Premium** | `16.000` | HET Zona 2 **Rp 15.400** (`Kepka Bapanas 299/2025`) | Di atas HET (`+Rp 600` / `+3,9%`) — perlu cek pasokan distributor. |
| **Beras Medium** | `14.000` | HET Zona 2 **Rp 14.000** (`Kepka Bapanas 299/2025`) | Tepat di batas atas HET Zona 2. |
| **Beras SPHP Bulog** | `12.000` | HET Zona 2 **Rp 13.100** (`Kepka Bapanas 299/2025`) | Terkendali di bawah plafon (`-Rp 1.100`). |
| **Cabai Merah Keriting** | `70.000` | HAP Konsumen **Rp 37.000–55.000** (`Perbadan 12/2024`) | Menembus batas atas HAP (`+Rp 15.000`). |
| **Cabai Rawit Merah** | `65.000` | HAP Konsumen **Rp 40.000–57.000** (`Perbadan 12/2024`) | Menembus batas atas HAP (`+Rp 8.000`). |
| **Gula Pasir Curah** | `18.500` | HAP Konsumen **Rp 17.500** (`Perbadan 12/2024`) | Di atas HAP nasional (`+Rp 1.000`). |


> [!WARNING]
> **Status bukti acuan.** Angka HAP cabai, bawang merah, dan gula pada tabel di atas **terverifikasi** dari lampiran `Perbadan 12/2024` yang terarsip. Angka HET beras Zona 2 (`Kepka Bapanas 299/2025`) **belum diarsipkan** dan berasal dari dokumen riset sekunder repo `harga`. Lihat berkas data terverifikasi [`het-hap-acuan.json`](het-hap-acuan.json).

---

## 3. Arsitektur Repositori `ihkaru/harga` & `ihkaru/harga-front` (TPID Intelligence Core Mempawah)

Hasil pemeriksaan kode sumber kedua repositori menunjukkan bahwa ekosistem TPID Kabupaten Mempawah sudah memiliki fondasi analitik siap pakai (*Laravel 11* API + *Quasar 2 / Vue 3* PWA):

```mermaid
flowchart LR
    SP2KP["api-sp2kp.kemendag.go.id (/trx/harga-harian, pasar_id=517)"] -->|"Cron sp2kp:update-data (SP2KPService)"| DB["DB Komoditas, Hargas, AnalisisHarga"]
    GSHEET["Google Sheets TPID Historis & Gabungan"] -->|"HargaService / KomoditasService"| DB
    WEATHER["Weather API (Mempawah + Singkawang, Sambas, Pontianak, Sanggau)"] -->|"WeatherService (temp & precip 7d)"| REPORT["TpidReportService"]
    HET["Tabel HET/HAP Statis (het.csv -> HETService)"] --> REPORT
    DB --> REPORT
    REPORT -->|"GET /api/tpid/report/{top-movers,komoditas/{id},full}"| AI["Pipeline AI Eksternal (n8n -> POST /api/analisis-harga)"]
    AI --> DB
    DB -->|"GET /api/{komoditas,harga,analisis-harga}"| FRONT["harga-front (Vue 3 / Quasar / Chart.js)"]
```

### Komponen & Kontrak Endpoint Kunci (`routes/api.php`)
- **Sinkronisasi Otomatis (`app/Console/Commands/UpdateSp2kpData.php` & `SP2KPService.php`):** Menarik `/trx/harga-harian` khusus `pasar_id=517` (`config/tpid.php`: `TPID_REGION_ID='mempawah'`, `TPID_DISTRICT='Mempawah Hilir'`), mencocokkan nama varian ke tabel `komoditas`, dan menulis indeks harian/mingguan/bulanan ke `hargas`.
- **Analitik Statistik & Konteks Cuaca (`TpidReportService.php` & `WeatherService.php`):** Menghitung perubahan harga 1 hari / 7 hari / 30 hari, rata-rata/min/max 90 hari, `sample_standard_deviation`, *Coefficient of Variation* (`cv_percentage`), `volatility_index` terhadap ambang dinamis komoditas, serta memadukan ringkasan curah hujan & hari kering (`precip < 1 mm`) untuk sentra sekitar Kalbar (Singkawang, Sambas, Pontianak, Sanggau).
- **Kalibrasi Regulasi (`HETService.php` & `het.csv`):** Menyamakan unit harga dengan ambang **Kepka Bapanas 299/2025** (Beras Zona 2), **Perbadan 12/2024** (HAP), dan nilai HET Minyakita (bersumber sekunder, penetapan Menteri belum diarsipkan). Hanya `Perbadan 12/2024` yang terarsip di repo ini.
- **Endpoint Analitik Publik & AI Callback:** `GET /api/komoditas`, `GET /api/komoditas/{id}`, `GET /api/update_komoditas`, `GET /api/tpid/report/top-movers`, `GET /api/tpid/report/komoditas/{id}`, `GET /api/tpid/report/full`, `GET|POST /api/analisis-harga`, dan `POST /api/analysis-feedback`.

---

## 4. Celah As-Is yang Harus Diselesaikan di Arsitektur Target (*To-Be*)

1. **Ketimpangan Spasial Pasar Tunggal:** Titik pantau SP2KP di Mempawah hanya 1 lokasi (**Pasar Sebukit Rama**, `pasar_id=517` di Mempawah Hilir) dan belum berstatus pasar acuan **IHK 2024** (`is_ihk2024=false`), sehingga berisiko menimbulkan bias sosial-ekonomi kota kabupaten terhadap wilayah pedalaman/pesisir (mis. Sungai Kunyit, Sadaniang, Toho, Segedong, Jongkat).
2. **Putusnya Jalur Data Pasokan & Logistik (`INATRADE` vs Harga):** Kolom `pasokan` pada `/trx/harga-harian` banyak bernilai `0.00`, sementara pelaporan distributor resmi berada di **INATRADE-OSS** (`Permendag 41/2025`) dan belum terhubung ke mesin analisis `harga`.
3. **Ketiadaan Jembatan ke Data Mikro (`SE2026` & `DTSEN`):** `harga` & `SP2KP` belum memanfaatkan **kode `KBKI` / `COICOP-10`** yang sudah tersedia di `/master/api/variant` untuk berkoordinasi dengan agregat usaha distribusi **SE2026** maupun peta kerawanan pangan **DTSEN** per desa/kecamatan.
4. **Ketergantungan Layanan & Aturan Statis:** Status `503` pada host `harga-api.dvlpid.my.id` serta penggunaan berkas `het.csv` statis menegaskan perlunya mengintegrasikan **TPID Intelligence Core** ke dalam kontrak VSA + CALM yang termonitor dan berbasis aturan regulasi berversi.
