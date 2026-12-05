# Kontrak Pengukuran Dampak (*Outcome Attribution Matrix*)

> **Fase Roadmap:** `PH-0022B` (`[AGENT - Cepat]`) | **Diverifikasi:** `2026-12-05`  
> **Kompas Utama:** Tujuan puncak Sistem Insight Nasional adalah **kesejahteraan masyarakat yang benar-benar terasa di tingkat mikro** melalui ketepatan sasaran program dan anggaran pemerintah daerah. Angka makro **26 Target RPJMD 2025–2029** serta skor tata kelola **IPS EPSS**, **TPSS**, dan **keterisian DSSD SIPD** adalah **cermin dan efek samping terukur**, bukan tujuan akhir yang berdiri sendiri.  
> **Pagar Kejujuran (`RISK-07`):** Matriks ini membedakan secara tegas antara **Atribusi Langsung** (hal yang secara langsung dihasilkan/diperbaiki oleh sistem dan pembinaan) dan **Kontribusi Deskriptif** (indikator makro/kesejahteraan warga yang dipengaruhi banyak faktor ekonomi-sosial di luar data).

---

## 1. Hirarki Pengukuran 4 Lapis (Dari Aktivitas Hulu ke Kesejahteraan Warga)

| Lapis | Jenis Ukuran | Cara Mengukur Deterministik | Batas Klaim |
|---|---|---|---|
| **Lapis 1 — Kesiapan & Keragaman Hulu** | Cakupan 6 tingkatan, 23 OPD, 67 desa, DSSD, & mutu berkas | `sin diversity --with-db --json`, `sin quality --json`, `bun run release:gate` | **Atribusi langsung** (terukur otomatis di PostgreSQL 16 & repo) |
| **Lapis 2 — Pemakaian Nyata di Kegiatan Rutin** | Jumlah keluaran yang benar-benar dibawa & dipakai di rapat terjadwal (TPID, RKPD, LPPD/LKPJ, Forum SDI) & jam review OPD (`<= 1` jam) | Log reaksi peta sponsor (`PH-0019Q`/`PH-0019V`), `/api/v1/deck/reactions`, pengukuran `PH-0019H` | **Atribusi langsung** (diverifikasi oleh pengguna manusia) |
| **Lapis 3 — Cermin Tata Kelola Data (Efek Samping)** | Skor **IPS EPSS** (target 2028: `3,970` dari baseline final 2026 `2,90` `[praktisi]`), **TPSS** (`99,09`), dan kenaikan % keterisian **DSSD SIPD** | Evaluasi resmi EPSS/TPSS BPS & audit berkala `sin diversity --focus dssd` | **Atribusi parsial/kuat** (membutuhkan eksekusi pembinaan & bukti dukung OPD 2026–2027) |
| **Lapis 4 — Dampak Kesejahteraan Warga & Target RPJMD** | Ketepatan alokasi belanja di tengah kontraksi Belanja Modal (`23,05% -> 5,12% pagu` 2026) dan lintasan **26 Target RPJMD** (`Kemiskinan`, `TPT`, `Stunting`, `IPM`, `Gini`) | `bun run trajectory:report` (`PH-0035B`) + evaluasi program OPD & agregat mikro `SE2026`/`DTSEN` (Zona 1 enklave) | **Kontribusi deskriptif** — dilarang mengklaim sistem data tunggal menyebabkan perubahan makro (`RISK-07`) |

---

## 2. Matriks Keterkaitan Keluaran Sistem → Dampak Warga & Cermin Resmi

| Keluaran / Modul Sistem | Pemakai Utama (Peran) & Tunggangan Rutin | Manfaat Langsung bagi Kesejahteraan / Keputusan | Cermin RPJMD (26 Target) | Bukti Langsung EPSS / TPSS | Pengukuran DSSD / Keragaman (`sin diversity`) |
|---|---|---|---|---|---|
| **Audit Keragaman Data** (`sin diversity` & `/api/v1/diversity`) | BPS Mempawah, Walidata Diskominfo, Bapperida (*Forum SDI & PSS*) | Menunjukkan dalam <1 detik wilayah/OPD/urusan mana yang masih kosong/tertinggal agar pembinaan & anggaran tidak salah fokus | Menyorot `21/26` target belum ada data & `2` indikator usang | `20302`, `20501`, `50301` | Mengukur langsung % keterisian DSSD per urusan, LK-01, & cakupan 67 desa |
| **Gerbang Kesiapan Rilis OPD** (`bun run release:gate`, `PH-0036C`) | Prakom/Statistisi Diskominfo & 23 OPD (*Quality Gate Bank Oneda*) | Mencegah data cacat/ber-PII masuk publikasi & mengatasi kecemasan rilis OPD (`RISK-17`) lewat Grade A/B/C + Pertanyaan Sulit | Seluruh indikator sektoral OPD (`IPKD`, `Investasi`, `Stunting`, `Jalan`) | **`40103`**, **`20201`**, **`20501`**, **`20502`** | Menurunkan anomali 8 pola `PH-0013C` (`relisasi`, `nama__kecamatan`, ghost rows) |
| **Pelacak Lintasan 26 RPJMD + Fiskal** (`bun run trajectory:report`, `PH-0035B`) | Bapperida, BPKAD, Bupati, DPRD (*Form 3 RKPD <= 14 Feb & LPPD/LKPJ <= 31 Mar*) | Menyandingkan laju kebutuhan target pembangunan dengan ruang fiskal menyempit (`P7`: Belanja Modal `5,12%`, TKDD `-21,1%`) | **Seluruh 26 target Tabel 3.3 RPJMD** (khususnya 6 makro LPPD Ps. 6) | **`30302`** (analisis deskriptif), `20502` | Menutup celah 6 makro BPS vs output DSSD (`PH-0019F`) |
| **Lembar Bahan TPID Mingguan** (`bun run brief:tpid`, `PH-0019J`) | Disperindagnaker, TPID, Bupati (*Rapat TPID Mingguan*) | Deteksi dini lonjakan harga pangan pokok (`pasar_id=517` vs HET/HAP) untuk operasi pasar tepat waktu bagi warga | Stabilitas harga & daya beli (`Kemiskinan`, `Pertumbuhan Ekonomi`) | `20302` (ketepatan waktu), `30302` | Kanal harga harian SP2KP (`api_json`) |
| **Dosier 26 Indikator & Protokol 12 Jam** (`bun run dossier:generate`, `PH-0019O`/`P`) | Pimpinan BPS & OPD Pengampu (*Jawaban cepat DPRD/Bupati*) | Jawaban terpercaya <= 12 jam yang jujur soal batas ketidakpastian (`RSE`/`CI`) agar pimpinan tidak salah tafsir | 6 dosier prioritas (`Kemiskinan`, `TPT`, `LPE`, `IPM`, `Gini`, `Stunting`) | `30302`, `50103` (literasi), `40102` | Memantau progres `0/26` -> `6/26` -> `26/26` dosier terisi pakar |
| **Prototipe Deck 1-Klik** (`bun run deck:build`, `PH-0019U`/`V`) | Kepala BPS / Narasumber (*Forum Pemda & Musrenbang*) | Membuktikan manfaat nyata data dalam 20 menit untuk mengunci komitmen perbaikan hulu Lokus Emas **BPKAD & DPMPTSP-UKM** | Makro Kalbar vs Mempawah + fiskal + investasi | Pembuka *flywheel* EPSS 2028 (`3,970`) & TPSS (`99,09`) | Log reaksi pemakai tersimpan di PostgreSQL (`/api/v1/deck/reactions`) |
| **Paket 5 Quick-Win EPSS 2026** (`paket-quick-win-2026/`, `PH-0019Z`) | Bapperida, Diskominfo, BPKAD, DPMPTSP-UKM (*Batas 31 Des 2026*) | Menutup 5 indikator kelembagaan EPSS bernilai 1 tanpa beban rapat/aplikasi baru (`<= 1` jam koreksi) | Fondasi tata kelola `Indeks SPBE` & `RB` | **`50301`**, **`20301`**, **`20302`**, **`40102`**, **`40103`** | Terindeks Full-Text Search PostgreSQL (`sin search`) |
| **Profil 4 Desa Cantik & Wilkerstat `2026_1`** (`PH-0013E`/`PH-0015`) | 4 Pemdes/Kelurahan Mempawah Timur, Camat, Dinas PMD (*RKP Desa Juli–Des*) | Memfokuskan usulan RKP Desa di tengah penurunan Dana Desa `-67,3%` (`Rp 61,54 M -> Rp 20,14 M`) memakai agregat SLS non-PII | Akar rumput `Kemiskinan`, `Stunting`, & basis usaha mikro | TPSS & pembinaan Desa Cantik | Memantau perluasan dari `4/67` desa (`6,0%`) menuju 9 kecamatan |

---

## 3. Aturan Gerbang Keputusan (*Stop / Scale Criteria*)
1. **Gerbang Bukti Pemakaian (`A1`–`A3` pada [`06-arah-tujuan-dan-penarikan-mundur.md`](06-arah-tujuan-dan-penarikan-mundur.md)):** Jangan memperluas konektor generik (`PH-0024`–`PH-0032`) sebelum minimal **2 keluaran nyata** (mis. Deck 1-Klik, Lembar TPID, atau Form 3 RKPD/LPPD) dikonfirmasi terpakai oleh pengguna bernama (peran).
2. **Aturan Beban Kerja (`EA-09`):** Jika suatu keluaran menambah beban review OPD melebihi `1 jam/siklus` atau memicu permintaan formulir manual baru, sederhanakan atau hentikan.
3. **Aturan Benturan Tujuan:** Bila pengejaran dokumen administratif EPSS berbenturan dengan kebutuhan menghasilkan jawaban/rekomendasi nyata bagi warga & pimpinan daerah, **dampak nyata bagi warga dan pengambil keputusan menang**.
