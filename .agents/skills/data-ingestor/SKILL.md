---
name: data-ingestor
description: Use when building, testing, or running a new multi-format data ingestor (PDF, Excel, CSV, REST API, SDMX, GeoJSON) from village (desa) to national level into the Central SDMX+/GSBPM/Provenance database.
---

# Data Ingestor Skill (Manusia + Coding Agent)

Gunakan skill ini setiap kali ada sumber data baru dari desa, kecamatan, 23 OPD, provinsi, atau kementerian/lembaga pusat yang perlu masuk ke database sentral (`crates/sin-core`).

## Prinsip Wajib (*Code-as-Ingestor*)
1. **Jangan buat ETL manual tanpa jejak:** Setiap sumber wajib memiliki `collector_entity_id` kanonis dari `docs/references/00-index/actor-registry.json`, `tier` (`desa|kecamatan|opd|kabkot|provinsi|nasional`), dan bukti mentah ber-SHA256 (*Bronze*).
2. **Privasi mutlak (`EA-02`):** Tolak atau hapus seluruh kolom PII/BNBA (`nik`, `no_kk`, `nama_kk`, `nama_usaha_bang`, `alamat_rinci`, `creator`, `*_by_user`) sebelum data menyentuh database sentral Zona 2.
3. **Selalu uji dengan `--dry-run` dulu:** Verifikasi jumlah baris, aturan validasi GSBPM (`5.3 Review and Validate`), dan pemetaan indikator EPSS (`20201` akurasi, `20302` ketepatan waktu, `20501` keterbandingan, `20502` konsistensi) sebelum menulis ke database.
4. **Pasangkan Konteks Pakar:** Bila ditemukan *break-in-series*, keterbatasan sampel (`RSE`), atau anomali definisi, wajib catat ke `expert_contexts` dengan label bukti jujur (`data-publik`, `teks`, `dokumen-lokal`, `praktisi`, atau `hipotesis`).
5. **Verifikasi Provenance:** Setelah ingest selesai, jalankan `sin trace <obs_id> --json` pada minimal satu observasi untuk memastikan rantai asal-usul terhubung utuh sampai ke instansi pengumpul data.
