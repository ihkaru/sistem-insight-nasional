---
name: sin-editorial-publisher
description: Menyusun, menayangkan, dan mengiterasi artikel insight kebijakan + deck presentasi 1-klik pada portal web laravel-rust (`sin-server`) lengkap dengan pagar epistemik (`EA-02`, `EA-04`, `RISK-07`, faset SDMX 3.0) serta siklus penarikan masukan manusia lewat CLI `sin feedback`.
---

# SIN Editorial Publisher & Human Feedback Loop

Skill ini memandu agen saat membuat atau memperbarui artikel insight, mengubahnya menjadi paparan 1-klik, dan memproses masukan tulisan bebas dari pengguna nyata (Kepala BPS, Diskominfo, OPD, Desa Cantik, Pimpinan Daerah).

## 1. Prasyarat Kejujuran Data (Sebelum Menulis)

1. Tarik seluruh angka dari basis data sentral `sin` atau snapshot terverifikasi; jangan pernah menebak angka.
2. Periksa faset SDMX 3.0 (`price_basis`, `growth_basis`, `frequency`, `base_year`) agar ADHB, ADHK, y-on-y, dan q-to-q tidak pernah tercampur.
3. Periksa `data_quality_flags`:
   - Jika terdapat `panel_attrition_partial_release`, **dilarang** menyusun peringkat lintas kabupaten/kota untuk tahun parsial tersebut.
   - Jika `child_exceeds_parent_additive` atau flag anomali lain muncul, nyatakan terbuka pada bagian keterbatasan.
4. Periksa jumlah dosier pakar berstatus `terisi`:
   - Jika `< 6` dosier terisi, kunci mode artikel pada **`T1_DESKRIPTIF_TANPA_KLAIM_SEBAB`** (`RISK-07`) dan beri label `[HIPOTESIS]` pada dugaan faktor pendorong.
5. Terapkan **`EA-02` (Zero BNBA/PII)**: dilarang menampilkan nama warga, NIK, alamat rumah, atau sel agregat mikro `< 5`.

## 2. Standar Penulisan & Struktur Artikel (Dual-Mode Ready)

Ikuti panduan visual di `DESIGN.md` dan susun dokumen Markdown agar otomatis terbaca optimal pada **Mode Artikel HP** maupun **Mode Deck 1-Klik**:

- `# Judul Artikel` -> otomatis menjadi **Slide 1 (Sampul)** lengkap dengan metadata audiens & status epistemik.
- Setiap `## Subjudul Bagian` -> otomatis menjadi **1 Slide mandiri** pada Mode Deck.
- Jaga tiap bagian `##` tetap padat (1 pesan inti + 1 tabel ringkas atau 3–5 butir bernas) agar enak dibaca di HP dan tidak membludak di layar proyektor.
- Selalu akhiri artikel dengan bagian **Rekomendasi Aksi (dengan pemilik)** dan **Batasan Metodologi / Yang Belum Diketahui**.

## 3. Publikasi ke Portal Web (`laravel-rust` `sin-server`)

1. Simpan dokumen Markdown di folder referensi yang sesuai (`docs/references/03-kabupaten-kota/...` atau `docs/references/04-desa-kelurahan/...`).
2. Daftarkan slug, judul ringkas, gelombang uji, audiens, ringkasan 1 kalimat, dan path relatif berkas di katalog editorial (`crates/sin-server/src/services/editorial.rs`).
3. Pastikan berkas juga disalin ke runtime image pada `Dockerfile` jika berada di direktori baru.
4. Uji render lokal & validasi (`cargo nextest run`, `cargo test --doc`, `bun run check:all`).

## 4. Menutup Siklus Masukan Manusia (Web -> Postgres -> CLI `sin`)

Setiap artikel dan slide akhir di portal web memiliki **Kartu Konfirmasi & Masukan Lapangan** yang mengirim masukan terstruktur + tulisan bebas ke PostgreSQL (`insight_feedback`).

Untuk memproses umpan balik manusia secara rutin:

```bash
# 1. Tarik seluruh masukan tulisan bebas yang belum ditindaklanjuti
sin feedback list --status open --json

# 2. Filter berdasarkan artikel tertentu (mis. simulasi-t1-pdrb-q1-2026)
sin feedback list --slug simulasi-t1-pdrb-q1-2026 --status open

# 3. Pelajari koreksi angka/bahasa/konteks lapangan dari manusia,
#    perbarui artikel Markdown / dosier indikator terkait, lalu verifikasi.

# 4. Tandai masukan sudah ditindaklanjuti disertai catatan ringkas
sin feedback resolve <feedback_id> --note "Diperbarui di Bagian 4 sesuai konteks lapangan BPS Mempawah"
```

## 5. Daftar Periksa Pengiriman (*Delivery Gate*)

- [ ] **Bebas Jargon Repo (*Zero Repo-Jargon Rule*):** Tidak ada kode internal (`PH-XXXX`, `RISK-XX`, `EA-XX`, `laravel-rust`, `sin-server`, `sin feedback`, `panel_attrition_partial_release`, `T1_DESKRIPTIF_...`) di antarmuka web maupun narasi publik — gunakan bahasa BPS/Pemda yang alami.
- [ ] Tidak ada klaim sebab-akibat tanpa rancangan kausal.
- [ ] Tidak ada data pribadi/BNBA (UU 16/1997 & UU 27/2022 PDP).
- [ ] Nyaman dibaca di layar `360px` tanpa *horizontal overflow* dan target sentuh `>= 44px`.
- [ ] Mode 1-Klik Deck bekerja dengan tombol `←`/`→`, usap sentuh, `P` catatan pembicara, dan cetak PDF.
- [ ] Form konfirmasi mengirim sukses ke PostgreSQL dan terbaca kembali lewat `sin feedback list`.
