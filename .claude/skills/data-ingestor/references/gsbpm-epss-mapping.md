# Pemetaan Validasi GSBPM → Indikator EPSS & Label Bukti

Setiap pemeriksaan validasi dalam `validation_checks` wajib mengaitkan fase **GSBPM** (*Generic Statistical Business Process Model*) dan, bila relevan, kode indikator **EPSS** (Perban BPS No. 3/2022) agar hasil pemantauan data sekaligus menghasilkan bukti dukung pembinaan statistik sektoral.

## 1. Pemetaan GSBPM ↔ EPSS

| Fase GSBPM | Kode EPSS | Nama Indikator EPSS | Contoh Aturan Validasi di Ingestor |
|---|---|---|---|
| `5.3 Review and Validate` | `20201` | Penilaian Akurasi Data *(terverifikasi paparan interviu)* | Deteksi typo kolom (mis. `Relisasi` vs `Realisasi`), desimal campur (`.` vs `,`), nilai di luar rentang logis, baris rusak tertolak. |
| `7.1 Update Output Systems` | `20302` | Pemantauan Ketepatan Waktu Diseminasi *(terverifikasi)* | Membandingkan tahun data terbaru pada dataset terhadap jadwal *Advance Release Calendar* (ARC) / batas tahun berjalan. |
| `6.2 Validate Outputs` | `20501` | Keterbandingan Data *(cek ulang nama resmi di `PH-0019I`)* | Memeriksa keberadaan seri multi-tahun yang dapat dibandingkan antar-wilayah/waktu dan kesesuaian kode wilayah 10-digit Kemendagri/BPS. |
| `6.2 Validate Outputs` | `20502` | Konsistensi Statistik *(terverifikasi)* | Uji silang logis antarvariabel (mis. total pendapatan vs belanja + surplus/defisit BPKAD; cakupan K1 vs K4 kesehatan). |
| `5.3 Review and Validate` | `40103` | SOP Quality Gate Walidata *(cek nama resmi di `PH-0019I`)* | Kepatuhan metadata wajib (pengumpul data kanonis, satuan, periode, klasifikasi data, nol PII/BNBA). |

## 2. Label Bukti Wajib pada `expert_contexts`
Setiap catatan konteks pakar yang dimasukkan ke PostgreSQL wajib menggunakan salah satu label jujur berikut:
- `teks` — kutipan langsung dari peraturan/perundang-undangan yang diarsipkan di repo.
- `data-publik` — hasil hitung deterministik dari data publik resmi (WebAPI BPS, CKAN, SP2KP, DJPK).
- `dokumen-lokal` — bersumber dari arsip internal/pelatihan yang tersimpan di `docs/references/`.
- `praktisi` — pengetahuan lapangan atau klaim praktisi BPS/OPD yang belum memiliki dokumen resmi.
- `hipotesis` — dugaan analitis atau interpretasi awal yang masih perlu diverifikasi lapangan / uji RSE.
