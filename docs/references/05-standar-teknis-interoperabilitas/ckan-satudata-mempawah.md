# Audit Teknis Portal Satu Data Mempawah (`satudata.mempawahkab.go.id`)

Terakhir diverifikasi via live HTTP API probe: `2026-12-04`

---

## 1. Identitas & Arsitektur Teknis As-Is

Portal Satu Data Kabupaten Mempawah (**Bank Oneda**) dikelola oleh **Dinas Komunikasi dan Informatika Kabupaten Mempawah** (`kab-6102-walidata`).

Hasil probe `GET https://satudata.mempawahkab.go.id/api/3/action/status_show`:
```json
{
  "site_title": "Satu Data Kabupaten Mempawah",
  "site_description": "Portal Resmi Satu Data Kabupaten Mempawah",
  "ckan_version": "2.9.7-satudata-compat",
  "laravel_version": "13.29.0"
}
```
**Temuan Kunci:**
- Backend bukan instalasi CKAN Python klasik, melainkan **Laravel `13.29.0`** yang menyediakan antarmuka kompatibilitas **CKAN Action API v3 (`2.9.7-satudata-compat`)**.
- Berbeda dengan portal provinsi (`data.kalbarprov.go.id`) yang mengaktifkan CKAN `datastore` & `datapush`, Bank Oneda Mempawah melayani dataset terutama sebagai lampiran berkas (*resource downloads* dalam format `XLSX`, `CSV`, `XLS`).

---

## 2. Profil Data Aktual (Audit Penuh 426 Dataset, 2026-12-04)

| Metrik | Nilai Teramati |
|---|---|
| Total Organisasi (OPD) | **23 Organisasi** |
| Total Dataset Terpublikasi | **426 Dataset** *(0 dataset tanpa resource)* |
| Total Resource Berkas | **3.915 Resource** |
| Distribusi Format Keseluruhan (426 dataset) | `XLSX`: 1.840, `CSV`: 1.818, `csv`: 122, `xlsx`: 119, `XLS`: 16 *(241 huruf kecil + 16 XLS lawas)* |
| OPD Teratas berdasarkan Jumlah Dataset | Dinkes PPKB (121), Dinas Pertanian KP & Perikanan (65), RSUD dr. Rubini (39), DPMPTSPKUKM (25), Dikporapar (24), DINSOSPPPAPMPEMDES (21), Disperindagaker (20) |
| OPD Lokus Emas EPSS 2028 | DPMPTSPKUKM (25 dataset / 134 resource) & BPKAD (**3 dataset / 19 resource**) |

---

## 3. Perilaku Endpoint & Guardrails Akses Agent

| Endpoint | Status | Catatan Teknis |
|---|---|---|
| `/api/3/action/status_show` | `HTTP 200` (JSON) | Terbuka untuk pembacaan metadata |
| `/api/3/action/organization_list?all_fields=true` | `HTTP 200` (JSON) | Mengembalikan 23 organisasi beserta UUID, `name` (slug), dan `title` |
| `/api/3/action/group_list?all_fields=true` | `HTTP 200` (JSON) | Mengembalikan daftar topik/grup (Budaya, Ekonomi, Infrastruktur, Kependudukan, Kesehatan, dll.) |
| `/api/3/action/package_search?rows=...` | `HTTP 200` (JSON) | Mengembalikan daftar dataset beserta tautan download resource |
| Rute HTML (`/`, `/api-docs`) | `HTTP 200` (WAF Challenge) | Saat diakses dengan klien non-browser (`curl`), server mengembalikan halaman tantangan aaPanel WAF. **Agent dilarang mem-bypass WAF; gunakan API JSON `/api/3/action/*` secara langsung atau dokumentasi yang diberikan operator.** |

---

## 4. Celah Kualitas Data As-Is (Peluang Pembinaan 2027)
Dari inspeksi awal metadata CKAN:
1. **Slug vs Nama Resource:** Ditemukan dataset dengan slug tahun lama (`sengketa-perusahaan-pekerja-tahun-2019`) namun berisi resource tahun baru (`Jumlah Perselisihan Hubungan Industrial 2024.xlsx`).
2. **Inkonsistensi Kapitalisasi Format:** Campuran `XLSX`/`xlsx` dan `CSV`/`csv`.
3. **Absennya DataStore Queryable API:** Karena data berada dalam file `XLSX`/`CSV` tanpa CKAN DataStore SQL, Coding Agent perlu melakukan *ingestion & schema normalization* terlebih dahulu sebelum menghasilkan insight lintas-OPD.
4. **Ketiadaan Tautan Langsung ke Metadata INDAH / Rekomendasi ROMANTIK di Metadata CKAN:** Peluang perbaikan proses bisnis untuk mendongkrak skor EPSS.
