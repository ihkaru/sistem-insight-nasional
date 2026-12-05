# Playbook Ingest Lintas Format & 6 Tingkatan (Desa → Nasional)

## 1. Format yang Didukung Murni Rust (`crates/sin-core/src/ingest.rs`)

| Format | Pustaka Rust | Catatan Parsing & Guardrail |
|---|---|---|
| **CSV / TSV** | `csv` | Deteksi otomatis pemisah koma `,` vs titik-koma `;` (umum di Excel Indonesia), normalisasi angka desimal koma (`124,5` → `124.5`), deteksi kolom `tahun`/`periode` dan `iddesa`/`kode_wilayah`. |
| **Excel** (`.xlsx`, `.xls`, `.ods`, `.xlsb`) | `calamine` | Membaca seluruh *worksheet* non-kosong; menyaring baris kosong/sub-total rusak dan mencatat jumlah baris tertolak ke `validation_checks`. |
| **PDF** | `lopdf` | Ekstraksi teks per halaman beserta metadata halaman & *checksum* `SHA-256`, lalu otomatis dipecah dan diindeks ke `knowledge_documents` + `document_chunks` (`tsvector` GIN) agar bisa dicari lewat `sin search`. Untuk PDF hasil pindai gambar (*scanned PDF*) tanpa teks tertanam, `sin-core` otomatis membaca pasangan teks hasil OCR/ekstraksi (`<stem>.txt` atau `../extracted/<stem>.txt`) sesuai aturan `docs/references/`. |
| **Markdown / Teks** (`.md`, `.txt`) | `TextDoc` | Memecah dokumen kebijakan, SOP, catatan pakar lapangan, atau paket *quick-win* menjadi *chunk* pencarian teks penuh (`tsvector` + GIN) lengkap dengan silsilah *Bronze* `SHA-256` & `prov_activities`. |
| **REST / JSON / CKAN / SP2KP API** | `reqwest` (`rustls-tls`) | Otomatis membersihkan kolom PII petugas (`creator`, `created_by_user`, `verifikasi_by_user`, dll.) sebelum validasi. Dilarang mem-bypass WAF/anti-bot (`EA-05`). |
| **GeoJSON / SDMX JSON** | `serde_json` | Mengekstrak `properties` fitur spasial (`iddesa`, `idsls`, `nmkec`, `nmdesa`) atau struktur observasi SDMX ke dimensi `JSONB` PostgreSQL. |
| **Snapshot Publik Mempawah** | `ingest_mempawah_snapshot` | Memuat 8 seri WebAPI BPS + metadata CKAN Bank Oneda (bitemporal & idempoten: re-ingest tanpa duplikat), 78 unit wilayah Wilkerstat 2026 (`geo_units` + alias historis), 6 relasi awal *entity graph* (`entity_links`), 3 cek kualitas otomatis (`20201`, `20302`, `20501`), dan 2 konteks pakar awal. |

## 2. Contoh Perintah per Tingkatan Pemerintahan

### Tingkat Desa / Kelurahan (`--tier desa`)
```bash
sin ingest file docs/references/04-desa-kelurahan/61.02-mempawah/wilkerstat-2026/6104_muatan.csv \
  --activity act-wilkerstat-2026 --collector kab-6102-bps --tier desa --area 6104 --prefix wilkerstat.muatan --dry-run --json
```

### Tingkat OPD / Dinas (`--tier opd`)
```bash
sin ingest file <berkas_opd.xlsx> \
  --activity act-opd-bpkad-apbd --collector kab-6102-bpkad --tier opd --area 6104 --prefix bpkad.apbd --unit rupiah --dry-run --json
```

### Tingkat Kabupaten / Kota (`--tier kabkot`)
```bash
sin ingest file docs/references/01-nasional/materi-pelatihan/raw/epss-2026/LK-Draf-Analisis-Hasil-EPSS-2026.xlsx \
  --activity act-epss-lk-2026 --collector kab-6102-bps --tier kabkot --area 6104 --prefix epss.lk --dry-run --json
```

### Tingkat Provinsi / Nasional via API (`--tier provinsi` / `--tier nasional`)
```bash
sin ingest api "https://api-sp2kp.kemendag.go.id/..." \
  --activity act-sp2kp-harian --collector nat-kemendag --tier nasional --area 6104 --indicator sp2kp.harga --unit rupiah --dry-run --json
```

## 3. Penjadwalan Rutin via `sin-server` (Coolify)
Untuk sumber yang perlu ditarik berkala (harian/mingguan/bulanan):
1. Daftarkan jadwal di `crates/sin-server/src/console/mod.rs` dalam `#[schedule::tasks]` memakai `schedule.job(IngestSourceJob { ... }).on_queue("ingest")`.
2. Kontainer `sin-scheduler` (`sin-server schedule:work`) akan mendorong job ke tabel `jobs` PostgreSQL dan kontainer `sin-worker` (`sin-server queue:work --queue=ingest,default`) mengeksekusinya dengan *retry* otomatis.
