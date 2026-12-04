# Pemeran & Sistem Ekosistem Tingkat Nasional

Terakhir diverifikasi: `2026-12-04`

---

## 1. Badan Pusat Statistik (`nat-stat-authority`)
**Peran:** Penyelenggara Statistik Dasar & Pembina Data Statistik dalam Satu Data Indonesia.

Sistem operasional utama yang relevan untuk integrasi dan validasi konteks:
1. **Portal WebAPI BPS (`https://webapi.bps.go.id`)** — RESTful API resmi berbasis JSON/XML untuk menarik indikator strategis, tabel dinamis, subjek, variabel, turunan variabel, publikasi, dan BRS lintas domain (`0000` nasional, `6100` Kalbar, `6104` Mempawah).
2. **INDAH — Indonesia Data Hub (`https://indah.bps.go.id`)** — Platform pengelolaan Standar Data Statistik (SDS) serta pelaporan metadata statistik (**MS-Keg**, **MS-Var**, **MS-Ind**).
3. **ROMANTIK Online (`https://romantik.web.bps.go.id`)** — Pengajuan dan penerbitan Rekomendasi Kegiatan Statistik Sektoral bagi K/L/PD agar tidak terjadi duplikasi survei dan rancangan kegiatan memenuhi kaidah metodologi.
4. **SIRUSA (`https://sirusa.bps.go.id`)** — Direktori rujukan nasional metadata, definisi variabel, dan klasifikasi baku (mis. KBLI/KBKI).
5. **SILASTIK (`https://silastik.bps.go.id`)** — Sistem layanan terpadu permohonan data statistik dan data mikro resmi BPS.
6. **Sistem EPSS (`epss.bps.go.id`)** — Kanal evaluasi penyelenggaraan statistik sektoral untuk menghitung Indeks Pembangunan Statistik (IPS).

---

## 2. Kementerian PPN / Bappenas (`nat-sdi-coordinator`)
**Peran:** Koordinator & Sekretariat Satu Data Indonesia Tingkat Pusat.
- Mengelola **Portal Satu Data Indonesia Nasional (`https://data.go.id`)** yang mengagregasi katalog data dari K/L dan Portal Satu Data Daerah (termasuk provinsi dan kabupaten/kota).
- Mengoordinasikan Forum Satu Data Indonesia Tingkat Pusat.

---

## 3. Kementerian Dalam Negeri (`nat-home-affairs`)
**Peran:** Pembina Satu Data Pemerintahan Dalam Negeri (Permendagri No. 5/2024) dan otoritas kode wilayah administrasi pemerintahan (provinsi, kabupaten/kota, kecamatan, kelurahan/desa).
- Kode Kemendagri menjadi kunci penghubung (*join key*) lintas sistem antara data administratif daerah (SIPD/e-Walidata/CKAN) dengan domain wilayah BPS.
