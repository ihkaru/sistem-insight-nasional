# Peta Sponsor Menurut Peran dan Log Reaksi

> **Status: draf kerja, belum diuji (`[hipotesis]`).** Sponsor ditulis menurut **peran jabatan** dan tidak pernah menurut nama orang. Kolom "mengapa" adalah dugaan kepentingan, bukan fakta. Daftar ini diperbarui oleh manusia setelah obrolan nyata. Latar: kolaborasi besar sering dimulai dari kemauan pimpinan dan paling berhasil di suasana informal `[praktisi]`, lihat [`05-peta-titik-nyeri-dan-arah-nilai.md`](../../../../architecture/05-peta-titik-nyeri-dan-arah-nilai.md) bagian 5. Risiko ketergantungan: `RISK-18`.

## 1. Aturan

- Tulis peran, bukan nama. Bila perlu merujuk orang, pakai `entity_id` peran di [`actor-registry.json`](../../../00-index/actor-registry.json), bukan nama.
- Catat reaksi, bukan penilaian pribadi. Cukup: tertarik, minta tambahan, menunda, menolak, beserta alasan yang diucapkan.
- Jangan mencatat isi percakapan pribadi atau informasi yang tidak relevan dengan topik.
- Satu topik sebaiknya punya **minimal dua** peran kandidat, supaya inisiatif tidak bergantung pada satu orang.
- Percakapan informal tidak diotomasi. Repo hanya menyiapkan bahan yang dibawa.

## 2. Peta Kandidat

| Topik | Peran sponsor kandidat | Dugaan kepentingan | Bahan yang dibawa | Forum rutin yang ditunggangi | Status |
|---|---|---|---|---|---|
| Penjelasan indikator RPJMD (dosier) | Kepala BPS Mempawah. Kepala Bapperida. Sekretaris Daerah | BPS: dipertanyakan saat indikator meleset. Bapperida: pengampu RPJMD. Sekda: koordinator pelaporan | Satu lembar dosier terisi (misalnya Kemiskinan) | Persiapan LKPJ/LPPD (31 Mar 2027), Renja | Belum diuji |
| Pengawasan mutu laporan kinerja | Kepala Inspektorat | LPPD wajib divalidasi inspektorat (menurut peta kegiatan rutin), dan SAKIP | Lembar capaian indikator berlabel keandalan | Validasi LPPD dan LAKIP SKPD (28 Feb 2027) | Belum diuji |
| Inflasi dan harga pangan | Kepala Disperindagnaker. Peran pimpinan TPID (Ketua dan Sekretaris, **SK TPID Mempawah belum diperoleh**, `PH-0019E`). Kepala Bapperida | Menjaga harga, bahan rapat | Lembar Bahan TPID Mingguan | Rapat TPID (jadwal lokal belum dikonfirmasi) | Belum diuji |
| Stunting | Kepala Dinkes-PPKB | Pengampu indikator stunting dan lokus EPSS 2026 | Dosier stunting dan metadata untuk bukti EPSS | Pembinaan statistik sektoral, rapat konvergensi bila ada | Belum diuji |
| Ketenagakerjaan (TPT) | Kepala Disperindagnaker | Pengampu bersama TPT dan lokus EPSS 2026 | Dosier TPT dan bukti kompilasi data pencari kerja | Pembinaan statistik sektoral | Belum diuji |
| Kemiskinan dan sasaran desil | Kepala Dinsospppapmpemdes. Kepala Bapperida | Pengampu bersama indikator kemiskinan, pengguna syarat desil | Dosier kemiskinan (tanpa data rumah tangga) | Forum perencanaan bantuan, Renja | Belum diuji |
| Keterbukaan data dan kesiapan rilis | Kepala Diskominfo (Walidata). Sekretaris Daerah (penandatangan surat pembinaan SDI) | Tata kelola Satu Data, surat bimbingan 2024 | Gerbang kesiapan rilis (bila sudah ada), Rencana Aksi SDI | Forum Satu Data | Belum diuji |
| Ko-adopsi Coding Agent (*Hub-and-Spoke*) | Pranata Komputer (Prakom) & Statistisi Diskominfo (Walidata) | Sudah memiliki jabatan fungsional teknis, butuh produksi cepat berbiaya nyaris nol untuk 23 OPD dan *quality gate* `40103` | Demo *live* prototipe deck, *playbook* aman Coding Agent (nol PII/BNBA), draf Rencana Aksi SDI 2027–2029 | Koordinasi Walidata, Forum Satu Data (`PH-0019Y`) | Belum diuji |
| Lokus Emas 2028 & konteks efisiensi fiskal | Kepala BPKAD. Kepala DPMPTSPKUKM. Kepala Bapperida | Dua lokus EPSS 2028 sekaligus urat nadi aliran uang & usaha mikro; butuh bukti objektif kapasitas fiskal vs target RPJMD dan cara *low-cost high-impact* | Prototipe deck 1-klik (slide BPKAD & DPMPTSP-UKM), perbandingan data fiskal DJPK vs target, draf bukti dukung 2026–2027 | Pembinaan statistik sektoral, Forum PD/Renja | Belum diuji |

Kolom pengampu bersumber dari Tabel 3.3 RPJMD [`rpjmd-2025-2029-target-indikator-kem-ppkf.md`](../regulasi/rpjmd-2025-2029-target-indikator-kem-ppkf.md). Selebihnya dugaan.

## 3. Log Reaksi (diisi manusia)

Baris kosong di bawah adalah templat. Isi setelah tiap obrolan atau forum yang membawa bahan.

| Topik | Peran | Forum | Bahan yang dibawa | Reaksi | Alasan yang diucapkan | Tindak lanjut |
|---|---|---|---|---|---|---|
| | | | | | | |

Reaksi yang diizinkan: `tertarik`, `minta tambahan`, `menunda`, `menolak`. Asumsi yang diuji log ini: `A1` pada [`06-arah-tujuan-dan-penarikan-mundur.md`](../../../../architecture/06-arah-tujuan-dan-penarikan-mundur.md).
