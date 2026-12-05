# Peta Titik Nyeri Pengguna dan Arah Nilai Repo

Dokumen ini memetakan tujuh titik nyeri yang disampaikan arsitek repo (BPS Kab. Mempawah), menelusuri akar masalahnya, lalu menetapkan respons repo, urutan prioritas, dan hal yang belum diketahui. Catatan mentah dari lapangan ada di [`pakar-lapangan/2026-12-04-...md`](../references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-12-04-bps-mempawah-titik-nyeri-pimpinan-dan-pertanggungjawaban-indikator.md).

**Penggerak bersama (*shared unifier*, `[praktisi]`):** di balik seluruh titik nyeri ini, hal yang menyatukan alam bawah sadar OPD, Kepala Dinas, Bupati, dan Kepala BPS adalah keinginan membawa Mempawah lebih sejahtera—**tidak hanya tergambar di angka makro, tetapi benar-benar dirasakan secara mikro**. Framing pembinaan sebab itu bergerak dari *"menagih bukti EPSS"* menjadi *"membantu memastikan program dan anggaran terbatas terasa dampaknya di warga"*, dengan EPSS sebagai hasil ikutannya.

**Label bukti** yang dipakai: `[teks]` = dikutip dari teks arsip dan dicek otomatis; `[praktisi]` = klaim lapangan; `[sekunder]` = sumber web yang ringkasannya dibaca tetapi halaman penuhnya tidak diverifikasi mesin; `[hipotesis]` = penilaian penyusun yang belum diuji.

## 1. Ringkasan

| # | Titik nyeri | Akar masalah (yang paling mungkin) | Respons repo | Status |
|---|---|---|---|---|
| P1 | Indikator RPJMD meleset, BPS dituntut menjelaskan cepat | Tiga lapis: keterlambatan monitoring, pengetahuan proses indikator tersimpan di kepala orang, dan ketidakpastian statistik | Dosier indikator (26), format jawaban standar, pelacak lintasan target | Dosier: kerangka dibuat. Pelacak: `PH-0035B` |
| P2 | Syarat desil sulit dicocokkan di lapangan | Desil adalah peringkat dari data yang bergerak, ada kesalahan inklusi dan eksklusi, dan umpan balik lapangan tidak terstruktur | Pra-cek desil agregat di enklave, protokol cek lapangan | Pilot: `PH-0041C` |
| P3 | OPD enggan merilis data karena sulit menjelaskan hasil tak terduga | Tidak ada kartu data, label keandalan, dan jawaban atas pertanyaan sulit sebelum rilis | Gerbang kesiapan rilis, mulai dari pencegahan | `PH-0036C` |
| P4 | Karya besar bermula dari kemauan pimpinan, paling berhasil secara informal | Keputusan kolaborasi diambil oleh orang, bukan oleh sistem | Lembar bahan satu halaman sebagai bahan obrolan, langkah HUMAN eksplisit | `PH-0019Q` |
| P5 | Arah: penjelasan atau aliran uang | Dua tujuan memakai fondasi data yang sama, tetapi tuas keputusannya berbeda | Kerangka tiga jalur (bagian 7) | Keputusan arsitek dan pimpinan |
| P6 | Jawaban harus siap kurang dari 12 jam | Tidak ada paket jawaban yang disiapkan sebelum ditanya | Protokol 12 jam, kartu angka hafalan | `PH-0041D` |
| P7 | Efisiensi memotong anggaran kegiatan hingga tunjangan; OPD butuh *low-cost high-impact* & penilaian target yang adil; mayoritas OPD belum tahu Coding Agent | Target RPJMD kaku meski ruang fiskal menyempit; kesenjangan literasi alat bantu berbiaya nol | Sandingkan konteks fiskal (DJPK/BPKAD) secara deskriptif vs target RPJMD; jalankan pola ***Hub-and-Spoke* Coding Agent** (BPS + Prakom/Statistisi Diskominfo sebagai mesin, 23 OPD terima hasil jadi) | `PH-0013D`, `PH-0019Y`, `PH-0019Z` |

## 2. P1: Apakah ini hanya efek dari monitoring yang terlambat?

**Tidak hanya itu.** Ada tiga lapis, dan masing-masing butuh obat berbeda.

| Lapis | Gejala | Obat |
|---|---|---|
| **Latensi monitoring** | Banyak indikator berperiode tahunan. Hasil baru muncul setelah tahun anggaran berjalan jauh atau selesai (jadwal rilis tiap indikator diisi di dosier, belum diverifikasi di repo) | Pelacak lintasan: bandingkan nilai terakhir dengan target tahun berjalan dan kenaikan per tahun yang dibutuhkan. Untuk indikator tahunan, pantau proksi yang lebih sering terbit (`[hipotesis]`, perlu dipilih bersama ahli indikator) |
| **Latensi pengetahuan** | BPS baru mencari tahu cara indikator diolah setelah ditanya | Dosier indikator yang disiapkan sebelum ditanya |
| **Ketidakpastian statistik** | Perubahan kecil di tingkat kabupaten bisa berada dalam galat sampling | Label keandalan dan bahasa yang membedakan "belum bisa dibedakan dari fluktuasi sampling" dari "tidak tercapai" `[sekunder: panduan UK Analysis Function dan ONS]` |

**Ujian terhadap anggapan "sebagian besar nilai berasal dari BPS".** Kolom pengampu pada Tabel 3.3 RPJMD menyebut BPS pada **10 dari 26** indikator (dihitung otomatis dari berkas arsip). Sisanya 16 diampu OPD atau dinilai evaluator eksternal (Nilai SAKIP, MCP KPK, Indeks Reformasi Birokrasi, dan sebagainya). Jadi anggapan itu hanya benar untuk **indikator hasil yang paling terlihat**: tiga dari lima indikator tujuan (IPM, Pertumbuhan Ekonomi, Rasio Gini) ditangani BPS. Catatan: kolom pengampu hanya petunjuk. Siapa yang mengukur tiap indikator harus dikonfirmasi di dosier.

**Pijakan hukum tuntutan penjelasan** `[teks]`: PP 13/2019 Pasal 16 mewajibkan laporan kepala daerah memuat "capaian pelaksanaan program dan kegiatan serta permasalahan dan upaya penyelesaian setiap urusan pemerintahan" dan "tindak lanjut rekomendasi" DPRD. Pasal 31 menetapkan peringkat EPPD, dan Pasal 32 menyatakan Gubernur sebagai wakil pemerintah pusat menyampaikan hasil EPPD kabupaten/kota kepada Menteri. Jalur Gubernur ini sebab itu masuk model CALM sebagai pemeran. Bukti ada di [`jangkar-hukum-pertanggungjawaban-indikator.json`](../references/01-nasional/regulasi/jangkar-hukum-pertanggungjawaban-indikator.json).

**Respons repo:**
1. **Dosier indikator** ([26 berkas](../references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/README.md)). Bagian otomatis memuat target, pengampu, kandidat variabel WebAPI BPS, dan pertanyaan yang lazim diajukan. Bagian pakar diisi BPS (definisi operasional, sumber, jadwal rilis, keandalan, faktor pengaruh, catatan perubahan metodologi). Dosier berstatus `kerangka` sampai bagian pakar diisi.
2. **Format jawaban standar** (lihat protokol 12 jam): angka, bandingannya dengan target, tingkat keyakinan, faktor pengaruh, yang sudah dilakukan, 1 sampai 3 rekomendasi, dan yang belum diketahui.
3. **Pelacak lintasan target** (`PH-0035B`): menghitung selisih ke target dan kenaikan yang dibutuhkan. Tidak membuat klaim sebab.

## 3. P2: Syarat desil dan kecocokan di lapangan

Akar masalah `[praktisi + sekunder + hipotesis]`:
- Desil adalah peringkat relatif dalam data yang diperbarui berkala. Pemeriksaan syarat memakai data pada satu waktu, sedangkan kondisi rumah tangga berubah.
- Ada kesalahan inklusi (yang tidak berhak terdaftar) dan eksklusi (yang berhak tidak terdaftar). Mekanisme koreksi yang disebut dalam sumber sekunder: cek lapangan, musyawarah desa/kelurahan, dan saluran usul/sanggah.
- Syarat program (desil 1 sampai 4, misalnya) sering ditulis tanpa memperhitungkan siapa yang akan memverifikasinya.

Respons repo (pilot, **bukan** sistem pencocokan individu):
1. Di enklave BPS, hitung per program: ambang desil, perkiraan jumlah sasaran per desa dengan **batas sel minimum** (sel kecil disembunyikan), dan selisih terhadap kuota program.
2. Repo hanya menerima agregat. Data individual tidak masuk repo. Dasar hukum dan hak akses pemrosesan DTSEN oleh BPS Mempawah harus dikonfirmasi lebih dulu (lihat [`aset-mikro-se2026-dan-dtsen-mempawah.md`](../references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/aset-mikro-se2026-dan-dtsen-mempawah.md)).
3. Keluaran berupa daftar periksa lapangan untuk dinas dan musyawarah desa, ditandai sebagai status sementara sampai cek lapangan selesai.
4. Risiko tercatat sebagai `RISK-16`.

## 4. P3: Pencegahan atau perbaikan tata kelola?

**Keduanya, tetapi pencegahan lebih dulu.** Alasannya: rasa takut merilis adalah penghambat yang membuat OPD tidak pernah mendapat umpan balik publik, dan umpan balik itu yang memperbaiki tata kelola. Memperbaiki tata kelola tanpa menurunkan rasa takut berjalan lambat (EPSS memang berjalan tahunan).

Gerbang kesiapan rilis (`PH-0036C`) memeriksa, sebelum sebuah dataset dirilis:
1. **Kartu data**: definisi, sumber, periode, unit, metode, pembaruan.
2. **Label keandalan** A/B/C. Aturan pemberian label ditetapkan bersama BPS dan belum ada.
3. **Pertanyaan sulit yang diantisipasi** beserta jawabannya (misalnya: "mengapa turun?").
4. **Kebijakan revisi**: siapa yang boleh merevisi dan bagaimana revisi diumumkan.

Praktik yang sejalan `[sekunder: OECD open data]`: terbitkan dengan pernyataan kualitas dan konteks naratif, kelola risiko alih-alih menghindarinya. Gerbang ini juga menyuplai skor tata kelola per OPD (`PH-0052`) dan bukti dukung EPSS.

## 5. P4: Kolaborasi dimulai dari pimpinan, paling berhasil secara informal

Repo tidak boleh berpura-pura menggantikan percakapan informal. Repo hanya bisa **membuat percakapan itu bernilai**. Rancangan:
- **Lembar bahan satu halaman** (contoh: lembar bahan TPID) yang bisa dibawa ke obrolan pimpinan. Isinya satu temuan yang bisa ditindaklanjuti, bukan dasbor.
- **Peta sponsor menurut peran** (bukan nama): kepala BPS, kepala Bappeda, Sekda, kepala OPD pengampu. Siapa sponsor tiap topik diisi manusia (`PH-0019Q`).
- **Catatan reaksi**: setiap lembar yang dibawa ke obrolan dicatat reaksinya (tertarik, minta tambahan, menolak, dengan alasan) supaya pola sponsor terbaca. Tanpa catatan ini, klaim "cara informal paling berhasil" tidak bisa diuji.
- Dasar teoretis `[sekunder]`: tata kelola kolaboratif membutuhkan dialog tatap muka, pembangunan kepercayaan, dan kemenangan kecil (Ansell dan Gash 2008). PerformanceStat/CitiStat menekankan rapat pimpinan rutin yang disertai tindak lanjut (Behn).
- Risiko: ketergantungan pada satu sponsor (`RISK-18`).

## 6. P6: Jawaban dalam 12 jam

Dua kelas pertanyaan yang berbeda:
1. **Pertanyaan yang bisa diantisipasi**: indikator RPJMD, inflasi, kemiskinan, pertumbuhan. Dosier dan kartu angka hafalan membuat jawabannya sudah siap.
2. **Pertanyaan tak terduga**: dijawab dengan protokol bertingkat. Rinciannya di [`protokol-12-jam.md`](../references/03-kabupaten-kota/61.02-mempawah/respons-cepat/protokol-12-jam.md). Latihan simulasi dijadwalkan sebagai `PH-0041D`.

Pertanyaan pengaruh investasi masuk kelas kedua. Jawaban 12 jam hanya boleh berupa gambaran deskriptif dan klaim sebab tetap dilarang tanpa rancangan kausal (`RISK-07`).

## 6B. P7: Tekanan Efisiensi Anggaran dan Coding Agent sebagai *Enabler*

Akar masalah `[praktisi + dokumen-lokal]`:
- Pemotongan anggaran kegiatan hingga tunjangan pegawai menekan moril dan kapasitas eksekusi OPD (arsip `2026-profil-lokus-dan-perbaikan-epss-mempawah.md` bahkan mencatat efisiensi `Inpres 1/2025` pernah membuat bukti rapat Forum SDI digantikan surat alasan efisiensi).
- OPD membutuhkan dua hal secara bersamaan: (1) konteks objektif saat target RPJMD sulit dicapai tanpa dana, dan (2) cara kerja **benar-benar *low-cost, high-impact*** agar sisa anggaran tidak salah sasaran.
- **Coding Agent** mampu menjadi bahan bakar utama *low-cost, high-impact* (audit ribuan berkas, membangkitkan deck 1-klik, dan menyusun draf dokumen EPSS/SDI dalam hitungan menit dengan biaya marginal nyaris nol), tetapi mayoritas OPD belum mengenalnya—kecuali **Diskominfo** yang memiliki fungsional **Pranata Komputer (Prakom)** dan **Statistisi**.

Respons repo (`RISK-19`):
1. **Konteks fiskal berdampingan dengan target RPJMD (`PH-0013D`, `PH-0035B`):** tarik data publik APBD/TKDD DJPK Kemenkeu agar tren kapasitas fiskal terbaca berdampingan dengan lintasan target RPJMD secara deskriptif (tanpa klaim sebab palsu, `RISK-07`) dan menjadi bahan argumen adil di forum Renja/RKPD serta BPKAD (Lokus Emas 2028).
2. **Model *Hub-and-Spoke* Coding Agent (`PH-0019Y`):** jangan paksa 23 OPD non-teknis belajar terminal atau Coding Agent. Jadikan **BPS Mempawah bersama Prakom & Statistisi Diskominfo** sebagai *Hub* yang mengoperasikan Coding Agent secara aman (`EA-02`, nol BNBA/PII masuk ke LLM eksternal), sementara 23 OPD (*Spoke*) cukup menerima hasil jadi yang langsung meringankan pekerjaan mereka.
3. **Pembuktian cepat *low-cost high-impact* (`PH-0019Z`):** bangkitkan draf siap koreksi (`<= 1` jam review) bagi 5 indikator EPSS non-analitik (termasuk Rencana Aksi SDI 2027–2029 yang tenggatnya 31 Des 2026) sebagai bukti nyata manfaat Coding Agent sebelum menuntut perubahan proses yang lebih berat.

## 7. P5: Penjelasan atau aliran uang? Kerangka tiga jalur

Keduanya memakai fondasi data yang sama, jadi tidak perlu dipilih sekarang. Yang perlu dipilih adalah **urutan**.

| Jalur | Kandidat | Latensi keputusan | Pemilik tuas ada? | Data tersedia sekarang? | Risiko |
|---|---|---|---|---|---|
| **A. Fondasi** | Dosier indikator dan jawaban cepat (P1, P6) | Cepat | BPS sendiri | Ya | Rendah |
| **B1. Aksi** | Lembar bahan TPID mingguan | Mingguan | Ya (TPID, Bupati) | Ya (SP2KP publik) | Rendah |
| **B3. Aksi** | Pra-cek desil agregat (P2) | Bulanan | Dinas program | Terbatas (butuh DTSEN di enklave) | **Tinggi** (privasi, eksklusi) |
| **B2. Aksi** | Percepatan belanja dan BTT | Mingguan hingga bulanan | BPKAD, Bupati | Belum (butuh realisasi belanja) | Sedang |
| **C. Evaluasi** | Pengaruh investasi | Lambat | Pimpinan | Parsial | **Tinggi** (klaim kausal) |

Penilaian di tabel ini adalah **hipotesis penyusun**, bukan hasil pengukuran.

**Rekomendasi:** mulai dari **A** karena murah, melindungi BPS dari titik nyeri yang paling mendesak (P1), dan memakai data yang sudah ada. Jalankan **B1** berdampingan sebagai engsel, karena sudah punya ritme mingguan dan pemilik tuas. Pilot **B3** hanya agregat. **B2** menunggu data realisasi. **C** terakhir.

Praktik aliran uang untuk inflasi yang tercatat `[sekunder: BI, media]`: strategi 4K, rapat tingkat tinggi dipimpin kepala daerah, operasi pasar, dan pemakaian Belanja Tidak Terduga. Belanja yang menumpuk di akhir tahun disebut sebagai masalah umum.

**Yang akan mengubah rekomendasi:**
- Pimpinan memprioritaskan percepatan uang: naikkan B2, dengan syarat data realisasi belanja bisa diakses.
- Dosier ternyata jarang terpakai (pertanyaan DPRD jarang): turunkan A, naikkan B1.
- Kesalahan eksklusi desil terbukti besar di Mempawah: naikkan B3, dengan pengamanan privasi.

## 8. Yang Belum Diketahui dan Keputusan Manusia

| Hal | Siapa yang memutuskan |
|---|---|
| Penekanan A atau B | **Diputuskan 2026-12-05: jalur A (fondasi) lebih dulu.** Lihat [`06-arah-tujuan-dan-penarikan-mundur.md`](06-arah-tujuan-dan-penarikan-mundur.md) |
| Indikator prioritas yang dosiernya diisi lebih dulu | **Diputuskan 2026-12-05:** Kemiskinan, TPT, Pertumbuhan Ekonomi, IPM, Gini, Stunting |
| Frekuensi pertanyaan DPRD/Gubernur dan indikator yang paling sering ditanya | Belum terukur |
| Waktu rata-rata menjawab pertanyaan cepat saat ini | Belum diukur |
| Hak akses dan dasar hukum pemrosesan DTSEN untuk pra-cek | Perlu dikonfirmasi |
| Aturan label keandalan A/B/C | Perlu ditetapkan bersama ahli sampling |

Panduan eksternal yang dipakai dan cara adaptasinya: [`pelajaran-akademisi-dan-komunitas.md`](../references/01-nasional/praktik-baik/pelajaran-akademisi-dan-komunitas.md).
