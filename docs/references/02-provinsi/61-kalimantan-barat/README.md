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

## 2. Payung Hukum Provinsi yang Terunduh

- **Peraturan Gubernur Kalimantan Barat Nomor 119 Tahun 2019 tentang Satu Data** (`regulasi/raw/Pergub-Kalbar-119-2019-Satu-Data.pdf`, 9 halaman + ekstrak TXT `regulasi/extracted/Pergub-Kalbar-119-2019-Satu-Data.txt`), diunduh dari `peraturan.bpk.go.id/Details/145472`. Mengatur penyelenggaraan Satu Data tingkat Provinsi Kalimantan Barat yang menjadi rujukan pembinaan dan interoperabilitas lintas kab/kota.

---

## 3. Verifikasi & Audit Portal Satu Data Kalbar (`data.kalbarprov.go.id`)

Hasil probe endpoint `status_show` dan audit `package_search` / `organization_list` (rekam jejak lengkap: [`audit-kalbar-ckan-2026-12-04.json`](audit-kalbar-ckan-2026-12-04.json)):
- **Status:** Aktif (`"success": true`).
- **Site Title:** `SATU DATA PROVINSI KALIMANTAN BARAT` — `"Bangun Kalbar Baru dengan Data"`.
- **Platform:** CKAN native dengan ekstensi aktif: `envvars`, `image_view`, `text_view`, `recline_view`, **`datastore`**, **`datapush`**.
- **Volume Katalog:** **15.204 dataset** di **25 organisasi terdaftar** tingkat provinsi (termasuk BPBD Prov. Kalbar 267, Dinas Kelautan dan Perikanan 140, Biro Perekonomian 66, Balitbang 62, Kesbangpol 61, BKAD 55, BKD 52, Bapenda 49, Bappeda 29).
- **Dataset dengan kata kunci `mempawah`:** **332 kecocokan** (*benchmark* lintas-daerah dan irisan kewenangan provinsi yang berlokasi/memuat Kab. Mempawah).
- **Peluang Arsitektur:** Karena Provinsi Kalbar mengaktifkan CKAN `datastore`, data tabular tingkat provinsi dapat dikueri secara terstruktur (SQL/JSON API) sebagai pembanding (*benchmark*) antar-kabupaten/kota bagi Kabupaten Mempawah.
