# Ekosistem Platform Pemerintah dalam SSN & Satu Data Indonesia

Terakhir diverifikasi: `2026-12-04`

Dokumen ini memetakan seluruh platform utama yang beroperasi di lapangan (dari nasional hingga desa) agar arsitektur **As-Is** tidak memiliki titik buta (*blind spot*), khususnya terkait beban input ganda OPD (*multi-portal fatigue*).

---

## 1. Platform Pembinaan & Diseminasi Statistik (BPS)

| Platform | URL | Peran Fungsional | Akses As-Is |
|---|---|---|---|
| **WebAPI BPS** | `https://webapi.bps.go.id` | REST API indikator makro, tabel dinamis, subjek, variabel per domain (`0000`, `6100`, `6104`). | HTTP API resmi (butuh `API_KEY` gratis). |
| **INDAH** *(Indonesia Data Hub)* | `https://indah.bps.go.id` | Pengajuan & inventarisasi Standar Data Statistik (SDS) serta pelaporan metadata `MS-Keg`, `MS-Var`, `MS-Ind`. | Portal web terintegrasi dengan identitas Romantik. |
| **ROMANTIK v3** | `https://romantik.web.bps.go.id` | Pengajuan, telaah Walidata, pemeriksaan BPS, dan penerbitan Rekomendasi Kegiatan Statistik. | Portal web (SSO BPS & Google/email Pemda). |
| **SPESIAL** | `https://spesial.web.bps.go.id` | Sistem Pembinaan Statistik Sektoral: rekam surat tugas, min. 6 RK, bukti fisik pembinaan, Monev Smt 1–2, TPSS, & **21 kelompok aliran data**. | `HTTP 200`; portal internal/mitra ber-login. |
| **SIMBATIK / EPSS** | `https://epss.bps.go.id` | Penilaian mandiri TPI, penilaian dokumen, interviu, harmonisasi, dan perhitungan skor **IPS** (5 Domain, 38 Indikator). | Portal web ber-login (TPI Pemda & TPB BPS). |
| **SIRUSA & SILASTIK** | `https://sirusa.bps.go.id`, `https://silastik.bps.go.id` | Direktori rujukan variabel/klasifikasi baku (KBLI/KBKI) & layanan permintaan data mikro resmi. | Portal web layanan publik & rujukan. |
| **DTSEN** *(Inpres 4/2025)* | Dikelola BPS | Basis Data Tunggal Sosial & Ekonomi Nasional (integrasi Regsosek, DTKS, P3KE, Dukcapil). | Akses terbatas/tertutup berbasis kewenangan & UU PDP. |

---

## 2. Platform Pemerintahan Daerah, Spasial, Keuangan, & Desa

| Platform | Pengelola | URL / Status Probe | Peran & Keterkaitan di Lapangan |
|---|---|---|---|
| **SIPD-RI (Modul e-Walidata)** | Kemendagri | `https://sipd-ri.kemendagri.go.id` (`HTTP 200`) | Pengisian **Data Statistik Sektoral Daerah (DSSD)** oleh OPD, diperiksa Walidata (Diskominfo) & Bapperida untuk basis perencanaan RPJMD/RKPD (Permendagri 70/2019 & 5/2024). **Di As-Is, sering terjadi input ganda dengan Bank Oneda!** |
| **Bank Oneda (Portal Satu Data Mempawah)** | Diskominfo Mempawah | `https://satudata.mempawahkab.go.id` (`HTTP 200` API) | CKAN compat (`2.9.7-satudata-compat`) di atas Laravel 13.29.0; **426 dataset**, **3.915 resource** (`XLSX`/`CSV`/`XLS`), **23 OPD**. |
| **Portal Satu Data Kalbar** | Diskominfo Prov. Kalbar | `https://data.kalbarprov.go.id` (`HTTP 200` API) | CKAN native dengan `datastore` & `datapush` aktif; data pembanding antar-kabupaten se-Kalbar. |
| **Portal Satu Data Nasional** | Bappenas (Sekretariat SDI) | `https://data.go.id` (`HTTP 200`) | Agregator katalog data nasional lintas K/L dan pemerintah daerah. |
| **JIGN / Ina-Geoportal** | BIG *(Pembina Data Geospasial)* | `https://tanahair.indonesia.go.id` *(timeout/unreachable saat probe dari jaringan lokal)* | Simpul jaringan geospasial nasional & kebijakan Satu Peta. |
| **SIKD / Portal DJPK** | Kemenkeu *(Pembina Data Keuangan)* | `https://djpk.kemenkeu.go.id` *(timeout/unreachable saat probe dari jaringan lokal)* | Data APBD & transfer ke daerah lintas pemda. |
| **Prodeskel & SDGs Desa** | Kemendagri & Kemendes | `https://prodeskel.binapemdes.kemendagri.go.id` (`HTTP 302`) | Basis data profil perkembangan desa/kelurahan dan pendataan mikro SDGs Desa (level akar rumput). |
| **JDIH Kab. Mempawah** | Bag. Hukum Setda Mempawah | `https://jdih.mempawahkab.go.id` (`HTTP 200`, WAF HTML) | Repositori produk hukum daerah (Perda, Perbup, Kepbup). |
