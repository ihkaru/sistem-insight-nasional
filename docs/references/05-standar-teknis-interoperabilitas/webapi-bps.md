# Spesifikasi Teknis WebAPI BPS (`webapi.bps.go.id`)

Terakhir diverifikasi: `2026-12-04`

Portal resmi pengembang: `https://webapi.bps.go.id/developer/` (memerlukan registrasi API Key / App ID resmi).

---

## 1. Kode Domain Kunci Studi Kasus

| Level | Wilayah | Kode Domain BPS (`domain`) | Kode Kemendagri |
|---|---|---:|---:|
| Nasional | Indonesia | `0000` | `-` |
| Provinsi | Kalimantan Barat | `6100` | `61` |
| Kabupaten | Kabupaten Mempawah | `6104` | `61.02` |

---

## 2. Pola Endpoint RESTful JSON

Format dasar permintaan `GET`:
```text
https://webapi.bps.go.id/v1/api/list/model/{model}/lang/{lang}/domain/{domain}/key/{API_KEY}/
```

Endpoint utama yang relevan untuk injeksi data dasar ke *Insight Engine*:

| Model (`{model}`) | Fungsi | Contoh Parameter Tambahan |
|---|---|---|
| `domain` | Daftar seluruh kode domain wilayah BPS | `lang/ind` |
| `subject` | Daftar subjek statistik (Sosial, Ekonomi, Pertanian, dll.) | `domain/6104` |
| `var` | Daftar variabel/indikator tabel dinamis yang tersedia | `domain/6104`, `subject/{id}` |
| `th` | Daftar tahun referensi yang tersedia untuk suatu variabel | `domain/6104/var/{var_id}` |
| `turvar` | Turunan variabel (mis. kelompok umur, lapangan usaha) | `domain/6104/var/{var_id}` |
| `data` | Mengambil nilai observasi aktual (*time series / cross-section*) | `domain/6104/var/{var_id}/th/{th_id}` |

---

## 3. Aturan Keamanan & Kredensial
- **Dilarang keras** menyimpan `API_KEY` BPS di dalam repositori Git, `GEMINI.md`, maupun skrip.
- Pada tahap implementasi konektor, `BPS_WEBAPI_KEY` wajib disuntikkan via *environment variable* / secret manager (mis. Infisical) saat runtime.
