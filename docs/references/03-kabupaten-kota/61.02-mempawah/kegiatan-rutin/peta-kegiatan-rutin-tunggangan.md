# Peta Kegiatan Rutin & Titik Tunggangan — Prinsip *Sekali Dayung, Dua-Tiga Pulau Terlampaui*

Terakhir diverifikasi: `2026-12-04`

Tujuan dokumen: setiap keluaran Sistem Insight Nasional harus **menempel pada kegiatan yang sudah wajib, sudah berjadwal, dan sudah ada penyelenggaranya**, supaya beban tambahan OPD mendekati nol dan satu keluaran menjawab beberapa sasaran sekaligus. Dasar hukum tenggat ada di [`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](../../../01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md). Seluruh tanggal dikelola di [`kalender-tenggat.md`](../../../00-index/kalender-tenggat.md) (bukti kutipan dicek otomatis), dan peta ini tidak menyalin tanggal agar tidak menyimpang.

> [!IMPORTANT]
> **Status verifikasi.** Kolom *Tenggat* hanya memuat angka yang dikutip dari teks peraturan di repo atau dari dokumen lokal yang sudah diarsipkan. Skor di bawah adalah **penilaian awal agent** dan baru sah setelah divalidasi dengan Bapperida/Disperindagnaker/Diskominfo (`PH-0019D`).

## 1. Skor Tunggangan (*Ride Score*, 0–5)

Satu poin untuk tiap kriteria yang terpenuhi:

| Kode | Kriteria | Pertanyaan uji |
|---|---|---|
| `R1` | **Wajib/rutin** | Apakah kegiatan sudah diwajibkan hukum atau surat resmi, sehingga sudah ada anggaran dan pelaksananya? |
| `R2` | **Tenggat tetap** | Apakah bisa dijadwalkan mundur (T-minus) dari tanggal yang pasti? |
| `R3` | **Multi-pulau** | Apakah satu keluaran menyentuh minimal 2 sasaran: IPS/EPSS, TPSS, target RPJMD, inflasi/TPID, LPPD/LKPJ, `SE2026`/`DTSEN`? |
| `R4` | **Beban tambahan ≈ 0** | Apakah coding agent menyiapkan draf dan OPD hanya mereview (target ≤ 1 jam, belum terukur), tanpa portal, form, atau rapat baru? |
| `R5` | **Data siap** | Apakah datanya sudah ada di repo atau endpoint publik, tanpa menunggu akses atau MoU? |

**Keputusan:** skor `≥ 4` dikerjakan sekarang sebagai *Minimum Viable Insight* (MVI, tanpa menunggu konektor); skor `3` dikerjakan setelah prasyarat tertutup; skor `≤ 2` ditunda.

> [!WARNING]
> **Penamaan indikator EPSS belum konsisten di repo.** Kode `20501`, `20502`, dan `30302` diberi arti berbeda di dokumen berbeda (mis. `20501` disebut *Keterbandingan Data*, *Pengolahan Data*, dan *kepatuhan konsep/klasifikasi*). Peta ini sengaja hanya memakai kodenya. Rekonsiliasi dari sumber primer dijadwalkan di `PH-0019I`.

**Anti-pola (dilarang):** portal/aplikasi baru; rapat khusus baru untuk menyajikan insight; form input baru bagi OPD; membangun konektor penuh sebelum ada konsumen dengan tenggat; dasbor tanpa acara pemakai.

**Pembagian kerja hibrida:** `[AGENT]` mengumpulkan data, menghitung, menulis draf, dan menjalankan guardrail RSE/disclosure; `[HUMAN]` memvalidasi dan membawa draf ke rapat yang **sudah terjadwal**.

## 2. Peta Kegiatan Rutin

| # | Kegiatan | Siklus & Tenggat | Pelaksana (`entity_id`) | Keluaran yang ditunggangi (MVI) | "Pulau" yang ikut terlampaui | Data siap | Skor |
|---|---|---|---|---|---|---|:-:|
| 1 | **Rakor Pengendalian Inflasi Daerah** (Kemendagri) dan rapat **TPID** | Mingguan, Senin, hibrida; BPS memaparkan IPH. *Sumber: rilis Kemendagri via web, belum diarsipkan; format dan jadwal TPID Mempawah belum dikonfirmasi.* | `nat-home-affairs`, `kab-6102-tpid`, `kab-6102-bps`, `kab-6102-enumerator-pasar` | **Lembar Bahan TPID Mingguan**: harga Pasar Sebukit Rama (`pasar_id=517`) vs HET/HAP, volatilitas, cuaca. Contoh keluaran jadi: [`contoh-lembar-bahan-tpid-2026-12-04.md`](contoh-lembar-bahan-tpid-2026-12-04.md). Dasar teknis: [`sp2kp-kemendag-dan-harga-api.md`](../../../05-standar-teknis-interoperabilitas/sp2kp-kemendag-dan-harga-api.md) | Inflasi/IPH; eviden indikator EPSS `20501`/`20502`/`30302`; sasaran intervensi mikro `SE2026`/`DTSEN` (jembatan `KBKI`/`COICOP-10`) | SP2KP publik, `het.csv` | **5** |
| 2 | **Renja Perangkat Daerah, Forum PD, Musrenbang, RKPD** | Surat edaran ≤ minggu ke-2 Feb; Musrenbang kecamatan ≤ minggu ke-2 Feb; Musrenbang kab ≤ minggu ke-4 Mar; rancangan RKPD ≤ minggu ke-1 Apr; rancangan akhir ≤ akhir Mei; RKPD ditetapkan Juni | `kab-6102-koordinator-daerah` (Bapperida), `kab-6102-opd-produsen-data`, `kab-6102-kepala-daerah` | **Lembar Bahan Renja per OPD**: capaian indikator vs 26 target RPJMD, tren DSSD, catatan RSE | **IPS sebagai indikator RKPD urusan statistik** (Permendagri 14/2026); `EPSS 20501`/`30302`; konsistensi data lintas dokumen | DSSD `5.338` indikator, tabel RPJMD, audit CKAN | **5** |
| 3 | **Pembinaan Statistik Sektoral** (4 sesi, Surat Sekda `500.14.1/7358/DISKOMINFO-C`), **EPSS** (pleno provinsi Sept 2026), **TPSS** (Monev Smt 1 dan 2) | Semester; siklus EPSS tahunan | `kab-6102-bps`, `kab-6102-walidata`, `kab-6102-opd-produsen-data` | **Scorecard OPD** dan draf eviden indikator lemah, disajikan dalam sesi yang sudah ada | `EPSS`/`TPSS`; kesiapan Lokus Emas 2028 | Audit CKAN, kamus SDSN, profil lokus | **5** |
| 4 | **Laporan Kinerja SKPD (SAKIP), LPPD, dan LKPJ** (data LPPD wajib divalidasi inspektorat; kirim daring) | Laporan Kinerja SKPD ≤ **2 bulan** (akhir Feb, Perpres 29/2014 Ps. 21). LPPD dan LKPJ ≤ **3 bulan setelah** tahun anggaran berakhir (akhir Maret) | `kab-6102-kepala-daerah`, `kab-6102-inspektorat`, `kab-6102-opd-produsen-data` | **Lampiran capaian indikator** (agent menyusun, OPD mereview) | RPJMD; eviden indikator EPSS `20201`/`20501` | Sebagian (DSSD); format indikator LPPD belum ada di repo | **4** |
| 5 | **Forum Satu Data**: Daftar Data tahun berikutnya (Perbup 71/2020) dan **Rencana Aksi SDI** *(kanal operasional aktif: grup WA **Tenaga Entri Data SDI Mempawah**)* | Rencana Aksi **2024–2026 berakhir tahun ini**; dokumen penerus belum ada di repo. Jadwal rapat Forum belum terverifikasi; penagihan DDD/DDP 23 OPD berjalan aktif lewat grup WA | `kab-6102-koordinator-daerah`, `kab-6102-walidata`, `kab-6102-bps` | **Draf Rencana Aksi SDI 2027–2029** + **salinan baru Google Sheet DDD/DDP *pre-filled*** ([`audit-ddd-ddp-23-opd-mempawah.md`](../walidata-kabkot/audit-ddd-ddp-23-opd-mempawah.md)) siap review ≤1 jam | Eviden indikator EPSS `40302`/`50301`; `TPSS`; dasar anggaran statistik di RKPD | Draf Rencana Aksi 2024–2026, katalog DSSD, salinan *pre-filled* 23 OPD | **5** |
| 6 | **KUA-PPAS dan APBD** (RKA, Raperda) | KUA-PPAS ke DPRD ≤ minggu ke-2 Jul; sepakat ≤ minggu ke-2 Agu; Raperda disetujui ≥ 1 bulan sebelum tahun anggaran | `kab-6102-kepala-daerah`, `kab-6102-dprd`, `kab-6102-opd-produsen-data` | **Catatan eviden dampak** untuk usulan anggaran statistik sektoral dan pengelolaan keuangan (BPKAD) | IPS dalam RKPD; Lokus Emas BPKAD | RKA SIPD bersifat internal (tidak ada di repo) | **3** |
| 7 | **APBD Perubahan** dan **perubahan RKPD** | Perubahan RKPD mulai ≤ minggu ke-1 Jun; KUA-PPAS perubahan: disampaikan minggu ke-1 Agu, sepakat minggu ke-2 Agu | sama dengan #6 | **Evaluasi paruh tahun** (hasil s.d. triwulan II) | RPJMD; `TPSS` Monev Smt 1 | Sebagian | **3** |
| 8 | **RKP Desa dan Musrenbang Desa** (67 desa/kelurahan) | RKP Desa disusun Juli, ditetapkan ≤ akhir Sep, **daftar usulan ke bupati melalui camat ≤ 31 Des** (Permendesa PDTT 21/2020 Ps. 46) | `desa-6102-pemdes`, `kab-6102-walidata-pendukung-kecamatan`, `kab-6102-koordinator-daerah` | **Lembar Profil Desa** (kode wilayah 10 digit, agregat Wilkerstat per desa, indikator SDGs Desa) untuk menyusun usulan | SDGs Desa (target Des 2030), `DTSEN` tingkat desa, Desa Cantik, Prodeskel | Wilkerstat `2026_1` dan crosswalk 67/67; data desa lain belum | **4** |

## 3. Jendela Tunggangan Terdekat (Mulai Hari Ini)

```mermaid
flowchart LR
    D26["Des 2026: Rencana Aksi SDI berakhir (#5) dan usulan RKP Desa 31 Des (#8)"] --> J27["Jan-Feb 2027: surat edaran Renja dan Musrenbang kecamatan (#2)"]
    J27 --> M27["Feb-Mar 2027: Laporan Kinerja SKPD, Musrenbang kab, LPPD/LKPJ 2026 (#2 #4)"]
    M27 --> A27["Apr-Mei 2027: rancangan RKPD dan rancangan akhir (#2)"]
    A27 --> JN27["Jun 2027: RKPD ditetapkan dan perubahan RKPD (#2 #7)"]
    JN27 --> JL27["Jul-Agu 2027: KUA-PPAS dan APBD-P (#6 #7)"]
    W["Setiap Senin: Rakor Inflasi dan TPID (#1)"] -.-> D26
    W -.-> JL27
```

**Kesimpulan jendela:** jendela pertama yang realistis untuk menampilkan manfaat nyata adalah **Januari–Maret 2027** (Renja, Musrenbang, LPPD). Roadmap lama baru menyiapkan pilot setelah 9 slice konektor selesai (`PH-0024`–`PH-0032`), yaitu Q1–Q2 2027, sehingga berisiko **melewatkan jendela ini**. Perbaikannya ada di roadmap (`PH-0019B`–`PH-0019H`).

## 4. Kegiatan yang Belum Dipetakan (Butuh Konfirmasi Manusia)

| Kegiatan | Mengapa penting | Yang dibutuhkan |
|---|---|---|
| Jadwal lokal Musrenbang Desa dan program *Desa Cantik* | Tenggat nasional RKP Desa sudah terpetakan (#8), tetapi jadwal 67 desa belum | Jadwal dari DPMD dan Kecamatan (tidak ada di repo). `Permendagri 114/2014` belum ditemukan di BPK |
| Kalender survei rutin BPS Mempawah (mis. Sakernas/Susenas) dan publikasi hasil `SE2026` | Sumber agregat resmi untuk TPT, kemiskinan, dan klaster usaha | Dikonfirmasi langsung oleh BPS Mempawah (tidak ada di repo) |
| Pedoman evaluasi AKIP (Permenpan RB) | Perpres 29/2014 sudah diarsipkan, tetapi pedoman evaluasi dan jadwal penilaian belum | Cari dan arsipkan bila tersedia di BPK |
| Jadwal rapat TPID dan SK TPID Mempawah | Memastikan #1 benar-benar berjalan mingguan di tingkat kabupaten | Dokumen dari Setda/Disperindagnaker |
| Pedoman APBD TA 2027 (Permendagri 17/2026) | Landasan #6 untuk siklus tahun ini | PDF resmi (belum terverifikasi di BPK) |
