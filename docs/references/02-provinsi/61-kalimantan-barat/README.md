# Konteks Tingkat Provinsi: Kalimantan Barat (`61` / BPS `6100`)

Terakhir diverifikasi: `2026-12-04`

Folder ini diindeks dengan kode kanonis `61-kalimantan-barat` agar provinsi lain di Indonesia dapat ditambahkan secara paralel tanpa mengubah struktur repositori.

---

## 1. Pemeran Utama Tingkat Provinsi

| `entity_id` | Instansi | Peran dalam Ekosistem | Kanal / Sistem Resmi |
| :--- | :--- | :--- | :--- |
| `prov-61-bps` | **BPS Provinsi Kalimantan Barat** | Pembina Data Statistik & koordinator BPS Kab/Kot se-Kalimantan Barat | `https://kalbar.bps.go.id` (HTTP 302 -> `/id`) |
| `prov-61-walidata` | **Diskominfo Provinsi Kalimantan Barat** | Walidata Provinsi & agregator portal Satu Data Provinsi | `https://data.kalbarprov.go.id` (HTTP 200) |
| `prov-61-bappeda` | **Bappeda Provinsi Kalimantan Barat** | Koordinator Forum Satu Data Provinsi Kalimantan Barat | Integrasi perencanaan daerah & sinkronisasi dengan `data.go.id` |

---

## 2. Verifikasi Teknis Portal Satu Data Kalbar (`data.kalbarprov.go.id`)

Hasil probe endpoint `https://data.kalbarprov.go.id/api/3/action/status_show` (2026-12-04):
- **Status:** Aktif (`"success": true`).
- **Site Title:** `SATU DATA PROVINSI KALIMANTAN BARAT` — `"Bangun Kalbar Baru dengan Data"`.
- **Platform:** CKAN native dengan ekstensi aktif: `envvars`, `image_view`, `text_view`, `recline_view`, **`datastore`**, **`datapush`**.
- **Peluang Arsitektur:** Karena Provinsi Kalbar mengaktifkan CKAN `datastore`, data tabular tingkat provinsi dapat dikueri secara terstruktur (SQL/JSON API) sebagai pembanding (*benchmark*) antar-kabupaten/kota bagi Kabupaten Mempawah!
