# Arah Tujuan dan Penarikan Mundur (*Backcasting*) ke Kondisi As-Is

> [!IMPORTANT]
> **Pembaruan 2026-12-05.** Penyusun mengonfirmasi nilai final **EPSS 2026 sudah keluar**: pada **EPSS 2024** Mempawah meraih IPS **2,79** (peringkat **1** se-Kalbar), lalu pada **EPSS 2026** IPS naik menjadi **2,90** tetapi peringkat turun ke **8** `[praktisi]`. Angka `2,558` dan daftar 10 indikator bernilai 1 di dokumen ini berasal dari arsip tahap pleno provinsi EPSS 2026 sebelum hasil final keluar dan belum direkonsiliasi per indikator (`PH-0019T`). Bagian 3.2c dihitung ulang dengan `2,90` (celah ke `3,970` sekitar `1,07`, bukan `1,41`). Persiapan **EPSS 2028** bertumpu pada **bukti dukung tahun 2026 dan 2027** (lokus prioritas: **BPKAD** & **DPMPTSP-UKM**). Rencana menguji rantai sebab lewat prototipe deck 1-klik (*hilir dulu, lalu tarik perbaikan hulu*) ada di [`07-prototipe-deck-insight.md`](07-prototipe-deck-insight.md).

Dokumen ini menjawab dua pertanyaan arsitek (BPS Mempawah, koordinator pembinaan statistik sektoral bagi 23 OPD): **apakah tujuan dan metode repo ini arah yang benar**, dan **langkah apa yang harus benar, mundur dari tujuan sampai kondisi hari ini**.

**Label bukti:** `[teks]` dikutip dari arsip dan dicek otomatis. `[dokumen-lokal]` dari dokumen yang diarsipkan di repo tetapi bukan peraturan. `[praktisi]` klaim lapangan. `[hipotesis]` penilaian penyusun yang belum diuji. Angka yang dihitung ulang ada di bagian 3.2.

## 1. Ringkasan Jawaban

**Arah sudah benar, dengan lima koreksi.** Tujuan selaras dengan mandat pembinaan Anda dan punya alat ukur resmi (IPS EPSS, TPSS). Metodenya (agent menyiapkan, manusia memvalidasi, ditunggangkan pada kegiatan rutin) menekan biaya. Yang perlu dikoreksi:

1. **Rantai sebab belum diuji.** Repo mengandaikan insight → kepercayaan OPD → perbaikan proses → IPS naik. Tidak ada bukti di repo bahwa satu OPD pun sudah membaca keluarannya.
2. **Jalur pintas ke IPS ada dan tidak butuh mesin insight.** Dari 10 indikator EPSS bernilai 1, lima akar masalahnya adalah dokumen atau proses yang belum ada (bukan analitik). Itu pekerjaan pembinaan langsung.
3. **Sepuluh indikator terlemah belum cukup sendirian untuk mencapai target 2028** bila IPS adalah rata-rata sederhana (hipotesis, perhitungan di 3.2c dengan skor terbaru 2,90). Rumus resmi belum ada di repo.
4. **Rasio infrastruktur terhadap pengguna timpang.** Repo memuat `24` guard, `136` diagram, dan `17` slice kode, tetapi nol catatan pemakaian oleh OPD atau pimpinan.
5. **Dua tujuan bercampur dalam satu rumus.** Nilai bagi pengambil keputusan dan kenaikan IPS bisa berbenturan. Perlu aturan mana yang menang.

Keputusan yang dikunci hari ini ada di bagian 2. Penarikan mundur di bagian 5, dan 30 hari pertama di bagian 7.

## 2. Keputusan yang Dikunci (2026-12-05, oleh arsitek)

| Keputusan | Isi | Dampak |
|---|---|---|
| Jalur dahulu | **Fondasi** (dosier, jawaban cepat). Jalur aksi (TPID mingguan) tetap berjalan sebagai engsel, pilot desil dan percepatan belanja ditunda | Urutan di [`05-peta-titik-nyeri-dan-arah-nilai.md`](05-peta-titik-nyeri-dan-arah-nilai.md) bagian 7 berlaku |
| Dosier gelombang pertama | Tingkat Kemiskinan, Tingkat Pengangguran Terbuka, Pertumbuhan Ekonomi, IPM, Rasio Gini, Prevalensi Stunting | Ditandai di [indeks dosier](../references/03-kabupaten-kota/61.02-mempawah/dosier-indikator/README.md) lewat `prioritas` pada konfigurasi generator |
| Sponsor per topik | Menurut **peran jabatan**, bukan nama | [Peta sponsor](../references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/peta-sponsor-menurut-peran.md) dan log reaksi |

Stunting dan TPT dipilih sebagai jembatan ke pembinaan: Dinkes-PPKB dan Disperindagnaker adalah dua OPD lokus EPSS 2026 `[dokumen-lokal]`, jadi mengisi dosier keduanya sekaligus menghasilkan metadata dan bukti yang berguna bagi indikator EPSS.

## 3. Apakah Tujuan Ini Arah yang Benar?

### 3.1 Yang sudah tepat
- **Berpijak pada mandat, ukuran resmi, dan dorongan bersama.** Pembinaan 23 OPD adalah tugas Anda; EPSS 2024 = `2,79` (peringkat 1), hasil final EPSS 2026 = `2,90` (peringkat 8) `[praktisi]`, skor pleno arsip `2,558`, dan target EPSS 2028 = `3,970` (Sangat Baik, bukti dukung 2026–2027) `[dokumen-lokal]`. Di luar kepatuhan EPSS, penggerak batin bersama OPD, Kepala Dinas, Bupati, dan Kepala BPS adalah membawa Mempawah lebih sejahtera—tidak hanya di angka makro, tetapi terasa secara mikro `[praktisi]`.
- **Titik nyeri nyata.** Tuntutan penjelasan indikator punya dasar hukum rutin (PP 13/2019 Pasal 16, 31, 32 `[teks]`), dan pengalaman Anda sejalan dengan itu `[praktisi]`.
- **Biaya rendah by design.** Menunggangi kegiatan wajib berjadwal (`EA-09`) adalah cara terkuat agar tidak menambah beban OPD.
- **Kejujuran epistemik terjaga.** Klaim berlabel, guard memeriksa kutipan dan angka, hipotesis dipisahkan dari fakta.

### 3.2 Yang perlu dikoreksi

**a. Rantai sebab belum diuji.** Tidak ada catatan pemakaian di repo. Lembar TPID baru berupa contoh keluaran, dan repo tidak memuat catatan bahwa lembar itu sudah dibawa ke rapat (`PH-0019M` belum selesai). Selama itu belum terjadi, "insight meningkatkan kepercayaan OPD" adalah hipotesis, bukan fondasi.

**b. Dua akar masalah, hanya separuh yang butuh analitik.** Klasifikasi dari kolom "Akar Masalah Teramati" pada [`2026-epss-mempawah-baseline-dan-strategi-2028.md`](../references/03-kabupaten-kota/61.02-mempawah/pakar-lapangan/2026-epss-mempawah-baseline-dan-strategi-2028.md):

| Akar masalah | Indikator | Penyelesaian paling langsung |
|---|---|---|
| Dokumen atau proses belum ada | `20301` (klausul aktualitas di KAK), `20302` (Advance Release Calendar), `40102` (pakta netralitas), `40103` (SOP quality gate Walidata), `50301` (Rencana Aksi SDI) | Templat dan pendampingan dalam pembinaan. Tidak butuh mesin insight |
| Isi analitik belum ada | `20201` (akurasi), `20501` (keterbandingan), `20502` (konsistensi), `30302` (analisis), `50103` (literasi) | Dosier, profil kualitas, narasi tren: wilayah mesin insight |

Implikasinya: lima indikator bisa dikejar tahun depan dengan templat tanpa menunggu satu slice kode pun. Penilaian ini hasil klasifikasi penyusun dan perlu Anda koreksi.

**c. Sensitivitas IPS** `[hipotesis]`. Rumus agregasi dan bobot IPS tidak ada di repo. Perban BPS 3/2022 hanya menyatakan hasil penilaian terdiri atas indeks aspek, indeks domain, dan indeks pembangunan statistik `[teks]`, jadi agregasinya **berjenjang** (indikator → aspek → domain → IPS). Jumlah 38 indikator berasal dari dokumen pemetaan repo `[dokumen-lokal]`. Karena berjenjang, bobot efektif tiap indikator bisa berbeda: indikator pada aspek yang berindikator sedikit kemungkinan berbobot lebih besar. Perhitungan berikut hanya sensitivitas kasar dengan asumsi **rata-rata sederhana 38 skor berskala 1 sampai 5**:

| Perhitungan | Hasil |
|---|---|
| Total skor sekarang = 2,90 × 38 | ≈ 110,2 |
| Total skor target = 3,970 × 38 | ≈ 150,9 |
| Kenaikan total yang dibutuhkan | ≈ 40,7 poin |
| Sepuluh indikator bernilai 1 naik ke 3 / ke 4 / ke 5 (bila daftar arsip masih berlaku) | +20 / +30 / +40 poin |
| Sisa setelah semuanya naik ke 4 | ≈ 10,7 poin, yaitu ≈ +0,38 rata-rata pada 28 indikator lain |

Artinya, bila asumsi kasar ini mendekati kenyataan, memperbaiki 10 indikator terlemah menyumbang bagian terbesar (30 dari sekitar 40,7 poin bila semuanya naik ke 4) tetapi **belum cukup sendirian**, dan daftar 10 indikator itu sendiri perlu diperbarui dengan hasil final. Pada agregasi berjenjang angkanya bisa bergeser ke dua arah. Rumus sebenarnya diperoleh dulu dari petunjuk teknis EPSS sebelum strategi 2028 dikunci (`PH-0019R`).

**d. Timpang antara infrastruktur dan pengguna.** Repo terdaftar `24` guard, `136` diagram, dan `17` slice kode. Itu berguna karena membuat klaim bisa diaudit, tetapi nilai bagi pimpinan dan OPD belum terbukti. Aturan koreksi: **setiap tambahan guard, diagram, atau slice setelah ini harus punya pemakai bernama (peran) dan tanggal pakai**.

**e. Hirarki tujuan yang jelas (bukan mencampur tujuan akhir dan efek samping).** Selaras dengan kompas utama repositori ([`README.md`](../../README.md)):
- **Tujuan puncak (akhir):** kesejahteraan masyarakat yang benar-benar terasa di tingkat mikro melalui program dan anggaran pemerintah daerah yang tepat sasaran. Angka makro RPJMD serta skor EPSS/TPSS hanyalah **cermin dan efek samping terukur**, bukan tujuan akhir itu sendiri.
- **Tujuan operasional utama (jalur pembuka):** pertanyaan data pimpinan dijawab cepat, benar, dan jujur tentang ketidakpastiannya agar pimpinan dan OPD merasakan manfaat nyata data untuk mengarahkan program.
- **Tujuan turunan (efek samping yang ikut terangkat):** mutu tata kelola data 23 OPD naik dari hulu, tercermin pada IPS EPSS dan TPSS.
- **Aturan benturan:** bila mengejar dokumen administratif EPSS berbenturan dengan kebutuhan menghasilkan jawaban/rekomendasi nyata bagi warga & pimpinan, **dampak nyata dan kegunaan bagi pengambil keputusan menang**, karena itulah yang menjaga sponsor dan keberlanjutan pembinaan.

**f. Skala mikro (`SE2026`/`DTSEN`) harus menunggu bukti.** Itu tahap sesudah fondasi terbukti dipakai. Gerbang naiknya: bagian 6, asumsi A1 sampai A3 lolos.

**g. Ketergantungan pada satu orang & kesenjangan literasi Coding Agent.** Arsitek, koordinator pembinaan, dan pemilik repo adalah orang yang sama (`RISK-18`), sementara mayoritas OPD belum mengenal Coding Agent (`RISK-19`). Mitigasi termurah sekaligus *enabler* utama di era efisiensi: (1) dosier, protokol, dan peta sponsor ditulis agar orang kedua dapat memakainya; dan (2) jalankan pola ***Hub-and-Spoke* Coding Agent** bersama fungsional **Prakom & Statistisi Diskominfo** (`PH-0019Y`) sebagai co-operator dapur produksi aman, sementara 23 OPD non-teknis cukup menerima hasil jadi *low-cost, high-impact*.

### 3.3 Apakah metode tepat?

| Unsur metode | Penilaian |
|---|---|
| Agent menyiapkan, manusia memvalidasi | Tepat, **dengan syarat** validasi manusia tidak menjadi leher botol. Jam validasi Anda adalah sumber daya terlangka, jadi jumlah keluaran dibatasi oleh jam itu, bukan oleh kecepatan agent |
| Menunggangi kegiatan rutin | Tepat. Syaratnya jadwal lokal Mempawah diverifikasi (`PH-0019D`, `PH-0019E`) |
| Guard dan bukti verbatim | Tepat untuk klaim hukum dan angka. Jangan diperluas tanpa pemakai (3.2d) |
| Model CALM berlapis | Bernilai sebagai peta, tetapi bukan alasan untuk menunda pemakaian |
| Bahasa pengguna | Keluaran harus berbahasa BPS dan OPD, tanpa istilah repo, saat dibawa ke pimpinan |

## 4. Pohon Tujuan dan Ukurannya

| Tujuan | Ukuran | Kondisi sekarang | Target |
|---|---|---|---|
| **T-Utama** Kesejahteraan masyarakat terasa di tingkat mikro *(tujuan akhir)* | Ketepatan sasaran program/anggaran OPD ke desa, klaster usaha, dan keluarga rentan; angka makro & skor EPSS/TPSS membaik sebagai cermin & efek samping | Belum terukur pada program binaan | Terlihat pada pilot BPKAD, DPMPTSP-UKM, TPID, & program sosial pasca-gerbang A1–A3 |
| T0 Pertanyaan data pimpinan dijawab cepat, benar, jujur | Waktu jawab T1 dan tingkat koreksi sesudahnya | **Belum diukur** | ≤ 12 jam, garis dasar lewat `PH-0041D` |
| T1 Dosier siap sebelum ditanya | Dosier berstatus `terisi` | 0 dari 26 | 6 (gelombang pertama) lalu 26 |
| T2 OPD berani merilis data | OPD yang lolos gerbang kesiapan rilis | 0 | Ditetapkan setelah uji A3 |
| T3 Pembinaan 23 OPD naik | IPS EPSS dan peringkat kab/kota | 2,90 dan peringkat 8 `[praktisi]`. Skor arsip 2,558 belum direkonsiliasi | ≥ 3,970 (2028) dan peringkat naik |
| T4 Kinerja TPSS satker | IKU TPSS | Target 2026 = 99,09, capaian belum ada di repo | Mengikuti IKU berjalan |
| T5 Intervensi mikro terarah | Program yang memakai agregat `SE2026`/`DTSEN` | 0 | Setelah gerbang bagian 6 |

## 5. Penarikan Mundur: dari Tujuan ke Kondisi Hari Ini

Setiap baris menyatakan **apa yang harus sudah benar** sebelum langkah berikutnya bisa terjadi. Dibaca dari bawah (hari ini) ke atas (tujuan) untuk urutan kerja, dari atas ke bawah untuk logika penarikan. Tanggal berlabel mengikuti [`kalender-tenggat.md`](../references/00-index/kalender-tenggat.md).

| Langkah | Kondisi yang harus benar | Prasyarat dari langkah sebelumnya | Jangkar waktu | Status hari ini | Item roadmap |
|---|---|---|---|---|---|
| **M6** Penilaian EPSS 2028 | IPS ≥ 3,970 dan peringkat Kalbar naik. Bukti dukung 2026–2027 untuk 38 indikator siap, dua Lokus Emas (BPKAD, DPMPTSPKUKM) lengkap | Seluruh indikator kritis (sesuai rekonsiliasi hasil final EPSS 2026) ≥ 3 dan indikator lain naik rata-rata sesuai 3.2c | Siklus EPSS 2028 `[dokumen-lokal]` (bukti dukung 2026–2027 `[praktisi]`). Pleno Sept 2028 `[hipotesis]` | EPSS 2026 final `2,90`, peringkat 8 `[praktisi]` (pleno arsip `2,558`) | `PH-0052` dan seterusnya |
| **M5** Pembinaan 2027 berjalan | Empat sesi pembinaan memakai scorecard OPD, narasi *Makro → Mikro*, dan templat dokumen. Lokus Emas didampingi; bukti dukung 2027 terkunci | Deck terbukti bermanfaat (`PH-0019V`), gerbang rilis dan scorecard ada, *Hub-and-Spoke* Diskominfo jalan | Semester 1 dan 2 2027 | Surat Sekda pembinaan ada `[dokumen-lokal]`, scorecard belum | `PH-0036C`, `PH-0052`, `PH-0019Y` |
| **M4** Jendela Jan sampai Mar 2027 terpakai | Dosier gelombang pertama terisi dan dipakai di Renja, LAKIP SKPD, dan LKPJ. Lembar TPID dibahas di rapat berjalan. Konteks fiskal DJPK terbaca | Dosier terisi, jadwal lokal terverifikasi, sponsor mau membawa | Surat edaran Renja dan Musrenbang kecamatan 14 Feb, LAKIP SKPD 28 Feb, Musrenbang kab 28 Mar, LKPJ dan LPPD 31 Mar 2027 `[teks]` | 0 dosier terisi | `PH-0013D`, `PH-0019G`, `PH-0019P`, `PH-0035B` |
| **M3** Akhir 2026 sampai Jan 2027 (kunci bukti 2026 & uji hilir) | Prototipe deck diuji ke Kepala BPS/narasumber (`PH-0019V`). Draf Rencana Aksi SDI 2027–2029 & paket 5 dokumen EPSS siap (`PH-0019Z`). Obrolan Prakom/Statistisi Diskominfo berjalan (`PH-0019Y`). Arsip hasil final EPSS 2026 & rumus IPS diperoleh | Deck sudah dibetulkan (EPSS 2024 vs 2026), peta sponsor siap | **Batas tahun bukti dukung 2026 & berakhirnya Rencana Aksi SDI 2024–2026: 31 Des 2026** `[dokumen-lokal]`. Penetapan Data Prioritas pusat 31 Jan 2027 `[teks]` | Prototipe deck jadi; belum diuji pemakai. Penerus Rencana Aksi belum ada | `PH-0019G`, `PH-0019Q`, `PH-0019R`, `PH-0019T`, `PH-0019V`, `PH-0019Y`, `PH-0019Z`, `PH-0041D` |
| **M2** Minggu ini | Keputusan jalur dikunci, dosier prioritas ditandai, peta sponsor draf, asumsi dan ambang gagal ditulis | Kondisi hari ini | Hari ini 2026-12-05 | **Selesai oleh dokumen ini** | `PH-0019S` |
| **M1** As-Is | CALM As-Is, 26 dosier kerangka, kalender 41 peristiwa, 4 slice, 21 guard, prototipe deck, 0 pemakai tercatat | | | Diverifikasi guard | |

**Jalur kritis:** M2 → M3 → M4. Batas **31 Desember 2026** (26 hari dari hari ini) adalah tenggat ganda yang keras: berakhirnya Rencana Aksi SDI 2024–2026 (`50301`) sekaligus batas penguncian bukti dukung tahun pertama (**2026**) untuk EPSS 2028. Uji deck pada pemakai awal (`PH-0019V`) adalah syarat pembuka agar dorongan perbaikan hulu di 2027 punya legitimasi.

## 6. Asumsi Kritis, Cara Uji, dan Batas Berhenti

Ambang di bawah adalah **usulan penyusun**. Sesuaikan sebelum diuji. Tanggal periksa mengikuti jendela M4.

| # | Asumsi | Cara uji | Dianggap gagal bila | Periksa |
|---|---|---|---|---|
| A1 | Pimpinan mau menerima lembar bahan di forum yang sudah ada | Bawa Lembar TPID dan satu lembar dosier, catat reaksi di log sponsor | Tiga kesempatan berturut-turut tanpa tanggapan atau permintaan tambahan | Akhir Jan 2027 |
| A2 | Mengisi satu dosier prioritas cukup murah | Ukur jam pengisian enam dosier pertama (`PH-0019P`) | Rata-rata lebih dari 4 jam per dosier, atau lebih dari 1 jam review per OPD (target `PH-0019H`) | Akhir Jan 2027 |
| A3 | OPD mau merilis bila ada gerbang kesiapan | Pilot gerbang pada dua OPD lokus (Dinkes-PPKB, Disperindagnaker) | Kedua OPD tetap menahan rilis dengan alasan yang gerbang tidak jawab | Semester 1 2027 |
| A4 | Jawaban T1 bisa selesai dalam 12 jam | Satu latihan `PH-0041D` | Waktu aktual lebih dari 24 jam | Jan 2027 |
| A5 | Kenaikan IPS berasal dari kerja kita | Bandingkan indikator yang digarap templat atau dosier dengan yang tidak, pada penilaian berikutnya | Indikator yang digarap tidak lebih baik dari yang tidak | Penilaian EPSS berikutnya |

**Bila A1 atau A2 gagal:** hentikan pembuatan keluaran baru, perbaiki bentuk lembar dengan pemakai, baru lanjut. **Bila A3 gagal:** jalur desil dan keterbukaan tidak boleh dinaikkan. **Bila A5 gagal:** konsekuensinya untuk strategi 2028 perlu dibahas ulang, bukan disembunyikan.

## 7. Tiga Puluh Hari Pertama (Fondasi)

| Kapan | Pekerjaan | Pelaku |
|---|---|---|
| Pekan 1 | Isi dosier **Stunting** dan **TPT** (jembatan pembinaan), ukur jamnya. Draf peta sponsor dipakai di satu obrolan | HUMAN, agent menyiapkan draf definisi dari katalog |
| Pekan 1–2 | Peroleh petunjuk teknis perhitungan IPS (bobot dan agregasi) | HUMAN |
| Pekan 2 | Isi dosier **Kemiskinan**, **Pertumbuhan Ekonomi**, **IPM**, **Gini** | HUMAN |
| Pekan 2–3 | Susun draf **Rencana Aksi SDI 2027–2029** memuat daftar data prioritas | HYBRID |
| Pekan 3 | Satu **latihan 12 jam** memakai dosier yang sudah terisi | HYBRID |
| Pekan 4 | Evaluasi A2 dan A4, perbarui protokol dan konfigurasi dosier | AGENT + HUMAN |
| Sebelum 31 Des | Rencana Aksi SDI diajukan lewat kanal Forum SDI yang ada (bukan rapat baru) | HUMAN |

## 8. Yang Masih Perlu Keputusan atau Bukti

| Hal | Pemilik |
|---|---|
| Menerima atau mengubah pemisahan tujuan utama dan turunan (3.2e) | Arsitek |
| Menyesuaikan ambang gagal A1 sampai A5 | Arsitek |
| Rumus dan bobot IPS | Dokumen BPS (`PH-0019R`) |
| Konfirmasi klasifikasi lima indikator dokumen versus lima analitik (3.2b) | Arsitek |
| Jadwal forum lokal (Renja, TPID, Forum SDI) | `PH-0019D`, `PH-0019E` |
