# Repositori Konteks & Referensi (`docs/references/`)

Direktori ini adalah **Single Source of Truth (SSOT)** untuk seluruh konteks regulasi, standar teknis, pengetahuan pakar lapangan, dan hasil riset yang menjadi landasan arsitektur **Sistem Insight Nasional** (studi kasus awal: **Kabupaten Mempawah**, Kalimantan Barat).

> **Prinsip Desain Struktur:**
> Struktur folder di bawah `docs/references/` dipisahkan berdasarkan **tingkat tata kelola (governance tier)** dan **kode entitas kanonis** (bukan nama jabatan/nomenklatur yang mudah berubah), sehingga tahan terhadap pemekaran wilayah (provinsi/kabkot/desa baru), perubahan nomenklatur OPD/Dinas, maupun perubahan kelembagaan (misalnya melalui **RUU Statistik**).

---

## 1. Struktur Hierarki & Fleksibilitas Pemeran

```text
docs/references/
├── README.md                                  # Panduan tata kelola referensi & alur ingesti konteks
├── 00-index/
│   ├── actor-registry.json                    # Registri pemeran kanonis (ID stabil, kode Kemendagri/BPS, alias, histori perubahan)
│   └── context-source-catalog.md              # Katalog induk seluruh sumber konteks (regulasi, PDF scan, PPT, YouTube, web)
├── 01-nasional/
│   ├── regulasi/                              # UU 16/1997, PP 51/1999, Perpres 39/2019, Permen PPN, Permendagri 5/2024, Perban BPS, RUU Statistik
│   ├── lembaga-pusat/                         # BPS Pusat, Bappenas (Sekretariat SDI), Kemendagri, Komdigi, K/L Sektoral
│   ├── materi-pelatihan/                      # Ekstrak PDF/PPT pelatihan nasional (EPSS, Romantik, INDAH, GSBPM, SDMX)
│   └── transkrip-video/                       # Transkrip webinar/YouTube resmi BPS RI & Satu Data Indonesia
├── 02-provinsi/
│   └── 61-kalimantan-barat/                   # Kode Kemendagri 61 / BPS 6100 (provinsi lain dapat ditambah paralel)
│       ├── regulasi/                          # Pergub / Perda Satu Data & Statistik Provinsi Kalbar
│       ├── bps-provinsi/                      # BPS Provinsi Kalimantan Barat (pembina & koordinator regional)
│       ├── walidata-provinsi/                 # Diskominfo Prov. Kalbar (data.kalbarprov.go.id)
│       └── opd-provinsi/                      # Perangkat Daerah Provinsi (bappeda, dinkes, dll.)
├── 03-kabupaten-kota/
│   └── 61.02-mempawah/                        # Kode Kemendagri 61.02 / BPS 6104 (studi kasus awal; kab/kot lain dapat ditambah paralel)
│       ├── regulasi/                          # Perbup 70/2020, Perbup 71/2020, JDIH Mempawah, SK Forum Satu Data
│       ├── bps-kabkot/                        # BPS Kabupaten Mempawah (Pembina Data & Koordinator Pembinaan Statistik Sektoral)
│       ├── walidata-kabkot/                   # Diskominfo Kab. Mempawah (Bank Oneda / satudata.mempawahkab.go.id)
│       ├── opd-dinas/                         # Peran terdalam tingkat Kab/Kot: 23+ OPD/Dinas Produsen Data
│       │   └── _template-opd.md               # Template profil konteks, proses bisnis GSBPM, & backlog insight per OPD
│       └── pakar-lapangan/                    # Catatan tacit knowledge pakar statistik, koordinator sektoral, & operator OPD
├── 04-desa-kelurahan/
│   └── 61.02-mempawah/                        # Peran terdalam tingkat akar rumput (9 Kec, 7 Kel, 60 Desa; Desa Cantik)
│       ├── regulasi-desa/                     # UU Desa, Kepka BPS Desa Cantik, pedoman Agen Statistik Desa
│       └── profil-wilayah-dan-desa-cantik.md  # Pemetaan 9 kecamatan, perubahan nama (mis. Siantan -> Jongkat), & desa binaan
└── 05-standar-teknis-interoperabilitas/
    ├── sdmx-bps.md                            # Standar SDMX, DSD, Dataflow, Codelist, & integrasi SDS/INDAH
    ├── webapi-bps.md                          # Spesifikasi endpoint WebAPI BPS (domain 6104 Mempawah, 6100 Kalbar, 0000 Nasional)
    ├── ckan-satudata-mempawah.md              # Audit teknis CKAN 2.9.7 compat API (satudata.mempawahkab.go.id) & Kalbar (data.kalbarprov.go.id)
    ├── gsbpm-epss-mapping.md                  # Pemetaan 8 fase GSBPM ke 5 Domain / 19 Aspek / 38 Indikator EPSS (IPS)
    └── sumber-multimodal-workflow.md          # SOP ingesti PDF scanned, PDF PPT pelatihan, transkrip YouTube, & riset web
```

---

## 2. Format Sumber Konteks yang Didukung

Setiap dokumen konteks yang masuk ke `docs/references/` dicatat dalam `00-index/context-source-catalog.md` dengan status verifikasi:

| Jenis Sumber | Cara Pemrosesan ke Markdown | Metadata Wajib |
| :--- | :--- | :--- |
| **Peraturan / UU (Teks / JDIH)** | Unduh/verifikasi pasal inti & tautan resmi JDIH/BPK/peraturan.go.id | Nomor, Tahun, Judul, Status Berlaku/Dicabut, Tanggal Verifikasi |
| **PDF Scanned (Perbup/SK/Surat)** | Ekstrak via VLM/OCR ke Markdown terstruktur, simpan bukti halaman sumber | Sumber fisik, tanggal scan, hash/lokasi arsip raw |
| **PDF PPT Pelatihan** | Ekstrak slide, diagram proses bisnis, dan definisi teknis ke Markdown | Penyelenggara, tahun pelatihan, judul modul |
| **Transkrip Video YouTube** | Ambil subtitle/transkrip + ringkas poin operasional & kutipan narasumber | Channel, URL video, tanggal unggah, narasumber |
| **Riset Web / API Live Probe** | Kueri web & inspeksi langsung endpoint API resmi (CKAN, BPS, JDIH) | URL, tanggal akses, HTTP status, cuplikan skema |
| **Konteks Pakar Lapangan** | Wawancara/catatan koordinator statistik sektoral, wali data, & operator OPD/desa | Peran narasumber, tanggal, konteks kendala lapangan |

---

## 3. Alur Wajib Saat Menambahkan Konteks atau Dokumen Baru (Invarian)

Setiap kali menerima regulasi, PDF, paparan, hasil wawancara pakar, atau temuan API baru, ikuti urutan wajib berikut agar repositori tidak pernah *drift*:

1. **Klasifikasikan ke Governance Tier yang Tepat:** Simpan berkas pada folder tingkatannya (`01-nasional/` .. `05-standar-teknis-interoperabilitas/`), bukan di root repositori atau tercecer di `GEMINI.md`.
2. **Ekstrak & Jaga Batas Ukuran (`<= 25 MB`):** Setiap PDF di `raw/` wajib disertai berkas `.txt` atau `.md` hasil ekstraksi non-kosong. Bila dokumen utuh melebihi `25 MB`, arsipkan hanya bagian inti/ekstraknya dan cantumkan tautan resmi sumbernya.
3. **Daftarkan ke Katalog Induk:** Catat entri baru (sumber resmi/tautan, tanggal verifikasi, dan lokasi berkas) di [`00-index/context-source-catalog.md`](00-index/context-source-catalog.md).
4. **Sinkronkan Pemeran, Arsitektur, & Roadmap:**
   - Bila ada OPD/lembaga baru atau perubahan nomenklatur, perbarui [`00-index/actor-registry.json`](00-index/actor-registry.json) dengan `entity_id` kanonis.
   - Bila mengubah alur sistem, kontrol privasi, atau pemeran di `architecture/`, perbarui model FINOS CALM terlebih dahulu (node `actor` wajib menyertakan `(<entity_id>)`) dan jalankan `bun run calm:validate` + `bun run calm:docify`.
   - Bila menuntaskan atau memicu pekerjaan baru, perbarui [`../roadmap/`](../roadmap/README.md) (`PH-*`) dan [`../../README.md`](../../README.md).
5. **Validasi Sebelum Commit:** Pastikan nol path mesin lokal dan nol kredensial mentah, lalu jalankan `bun run check:all` sebelum commit melalui `.githooks/pre-commit`.

---

## 4. Aturan Evolusi (Anti-Fragile Governance)

1. **Jangan Menghapus Entitas Historis:** Jika dinas digabung/dipecah, kecamatan berubah nama (contoh: Kecamatan Siantan menjadi Kecamatan Jongkat), atau lembaga pusat berubah nomenklatur (mis. melalui RUU Statistik), tandai entitas lama dengan `"status": "superseded"` dan isi `"replaced_by"` di `00-index/actor-registry.json`.
2. **ID Kanonis Bersifat Stabil:** Model arsitektur FINOS CALM mereferensikan `entity_id` kanonis dari `actor-registry.json`, bukan nama tampilan yang bisa berubah.
3. **Verifikasi Sebelum Klaim:** Setiap angka, URL, dan pasal peraturan di dalam folder ini harus disertai sumber dan tanggal verifikasi.
