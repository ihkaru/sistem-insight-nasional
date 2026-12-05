# Register Risiko Tingkat Tinggi & Mitigasi (*High-Level Risk Register*)

Dokumen ini mengidentifikasi risiko-risiko strategis, hukum, metodologis, teknis, dan kelembagaan yang berpotensi menggagalkan pencapaian misi **Sistem Insight Nasional**, beserta strategi mitigasi arsitektural dan operasionalnya.

---

## Matriks Ringkas Risiko

| ID | Kategori | Risiko Utama | Dampak | Peluang | Pemilik Mitigasi |
|---|---|---|---|---|---|
| `RISK-01` | Birokrasi / Operasional | Kelelahan OPD akibat input ganda lintas aplikasi (SIPD e-Walidata, Bank Oneda, INDAH, ROMANTIK, SPESIAL) | Tinggi | Tinggi | `[HYBRID]` Walidata + Pembina + Agent |
| `RISK-02` | Kelembagaan | Ego sektoral & keengganan OPD berbagi data karena takut data kualitas rendahnya terlihat buruk | Tinggi | Sedang | `[HUMAN]` BPS + Bapperida + Forum SDI |
| `RISK-03` | Keberlanjutan SDM | Mutasi/rotasi pejabat & operator OPD (hilangnya *tacit knowledge* menjelang/pasca 2027) | Tinggi | Tinggi | `[HYBRID]` Dokumentasi repo + kaderisasi |
| `RISK-04` | Evolusi Regulasi | Perubahan mandat/nomenklatur pasca pengesahan **UU SDI (Okt 2026)**, **RUU Statistik**, & **Inpres 4/2025 (DTSEN)** | Tinggi | Tinggi | `[AGENT]` Actor Registry + CALM Timeline |
| `RISK-05` | Hukum & Privasi | Kebocoran data mikro individu / pelanggaran **UU PDP (27/2022)** & kerahasiaan statistik (**UU 16/1997**) | Kritis | Sedang | `[AGENT]` SDC + Local Processing + CALM Controls |
| `RISK-06` | Kualitas Data Hulu | Data CKAN heterogen (`XLSX`/`CSV` berubah kolom tiap tahun, tanpa satuan/kode wilayah baku) | Tinggi | Tinggi | `[AGENT]` Normalizer + Quality Scorecard |
| `RISK-07` | Metodologi & AI | Halusinasi AI, salah tafsir *break in series*, & generalisasi ilegal survei nonprobabilitas / sampel kecil | Kritis | Tinggi | `[HYBRID]` Pakar Lapangan + Guardrails RSE/DEFF |
| `RISK-08` | Integrasi Teknis | Sistem pemerintah tertutup / tanpa API publik (SIPD e-Walidata, SPESIAL) atau portal ber-WAF (`aaPanel`) | Sedang | Tinggi | `[HYBRID]` Jalur resmi ekspor + API publik |
| `RISK-09` | Keamanan Siber | Kebocoran `BPS_WEBAPI_KEY` atau kredensial internal ke repositori Git | Kritis | Rendah | `[AGENT]` Env/Secret Manager + Pre-commit scan |
| `RISK-10` | Ketergantungan AI | *Vendor lock-in* pada satu model/penyedia AI atau perubahan kualitas output model | Sedang | Sedang | `[AGENT]` Model-agnostic specs & test suite |
| `RISK-11` | Adopsi Kebijakan | *"So What?" Failure*: insight terlalu generik sehingga tidak dipakai Bupati/Kepala OPD | Tinggi | Sedang | `[HYBRID]` Co-design pertanyaan RPJMD/DPA |
| `RISK-12` | Akuntabilitas Dampak | Gagal membuktikan dampak terukur sistem terhadap skor **IPS EPSS** dan **TPSS SPESIAL** | Tinggi | Sedang | `[AGENT]` Baseline tracking & metrik IPS/TPSS |
| `RISK-13` | Adopsi / Beban Kerja | Insight berdiri sendiri, tidak menempel pada kegiatan rutin, sehingga dianggap kerja tambahan dan ditinggalkan OPD | Tinggi | Tinggi | `[HYBRID]` Bapperida + BPS + Agent (`EA-09`) |
| `RISK-14` | Waktu / Siklus | Terlewatnya jendela tenggat siklus (RKPD Jan–Jun, KUA-PPAS Jul–Agu, LPPD/LKPJ Mar) sehingga insight tiba setelah keputusan dikunci | Tinggi | Tinggi | `[AGENT]` Kalender T-minus + MVI sebelum konektor |
| `RISK-15` | Respons / Reputasi | Pertanyaan mendadak dijawab tanpa persiapan sehingga angka salah, atau sebab disimpulkan tanpa bukti | Tinggi | Sedang | `[HYBRID]` Dosier indikator + protokol 12 jam (`EA-10`) |
| `RISK-16` | Etika / Privasi | Pra-cek desil menimbulkan kesalahan inklusi atau eksklusi, atau membocorkan data rumah tangga | Tinggi | Sedang | `[HYBRID]` Hanya agregat di enklave, batas sel minimum, status sementara sampai cek lapangan |
| `RISK-17` | Adopsi / Tata Kelola | OPD takut merilis data yang sulit dijelaskan sehingga umpan balik publik tidak pernah terbentuk | Sedang | Tinggi | `[HYBRID]` Gerbang kesiapan rilis: kartu data, label keandalan, jawaban pertanyaan sulit |
| `RISK-18` | Sponsor / Politik | Inisiatif bergantung pada satu sponsor pimpinan atau tidak punya sponsor sama sekali | Tinggi | Sedang | `[HUMAN]` Peta sponsor menurut peran, lembar bahan untuk obrolan informal, catatan reaksi |
| `RISK-19` | Fiskal / Adopsi Teknis | Tekanan efisiensi (pemotongan kegiatan hingga tunjangan) vs target RPJMD kaku memicu demoralisasi OPD; memaksa 23 OPD non-teknis memakai Coding Agent berisiko ditolak | Tinggi | Tinggi | `[HYBRID]` Konteks fiskal deskriptif (DJPK/BPKAD) + pola *Hub-and-Spoke* Coding Agent (BPS & Prakom/Statistisi Diskominfo) |

---

## Rincian Analisis & Rencana Mitigasi per Risiko

### 1. Risiko Tata Kelola, Birokrasi, & SDM

- **`RISK-01` — Kelelahan OPD (*Multi-Portal Fatigue*):**
  - *Skenario:* Operator OPD harus mengisi data yang mirip ke **SIPD e-Walidata (Kemendagri)**, **Bank Oneda CKAN (Diskominfo)**, **INDAH/ROMANTIK/SPESIAL (BPS)**.
  - *Mitigasi:* Jangan menambah portal input baru bagi OPD. Sistem ini membaca langsung dari portal yang sudah diisi OPD (CKAN + ekspor terstandar SIPD e-Walidata) dan secara otomatis menghasilkan draf *MS-Keg/Var/Ind*, KAK, serta Bab Analisis Publikasi untuk meringankan beban operator (sesuai strategi *live workspace* PSS 2026).

- **`RISK-02` — Keengganan OPD Berbagi Data (*Defensiveness*):**
  - *Skenario:* OPD menahan data karena khawatir kekurangan data mereka terekspos.
  - *Mitigasi:* Gunakan narasi pembinaan yang konstruktif (*"membantu OPD tampil unggul di EPSS dan membenarkan kebutuhan anggaran/program OPD berbasis data"*). Mulai dari **2 Lokus Emas 2028 (BPKAD & DPMPTSPKUKM)** dan OPD bervolume data tinggi (`Dinkes-PPKB`, `Dinas Pertanian`) untuk menciptakan *success story* nyata terlebih dahulu.

- **`RISK-03` — Hilangnya Konteks Lapangan akibat Mutasi SDM:**
  - *Skenario:* Saat koordinator atau operator kunci dimutasi pada 2027–2028, seluruh konteks anomali data dan SOP hilang.
  - *Mitigasi:* Seluruh konteks pakar, profil OPD, surat/SK, dan alasan keputusan arsitektur disimpan persisten di `docs/references/` dan `docs/roadmap/` (bukan di ingatan pribadi atau grup WhatsApp semata).

### 2. Risiko Hukum, Regulasi, & Privasi

- **`RISK-04` — Perubahan Kerangka Hukum Nasional (UU SDI, RUU Statistik, DTSEN):**
  - *Skenario:* Pengesahan **UU Satu Data Indonesia (6 Oktober 2026)** tentang Data Dasar Nasional (DDN), pengimplementasian **Inpres 4/2025 (DTSEN)**, dan pembahasan lanjutan **RUU Statistik** mengubah pembagian peran/klasifikasi statistik resmi.
  - *Mitigasi:* Terapkan `EA-06` (*entity_id* stabil di `actor-registry.json`, pemisahan klasifikasi data Terbuka/Terbatas/Tertutup, serta *calm timeline* untuk melacak transisi As-Is -> Regulasi Baru -> To-Be).

- **`RISK-05` — Pelindungan Data Pribadi & Kerahasiaan Statistik (`UU 27/2022` & `UU 16/1997`):**
  - *Skenario:* Data individu/by-name-by-address (DTSEN, pasien RSUD/Dinkes, penerima bansos) bocor ke log, Git, atau API LLM eksternal, atau tabel agregat terlalu rinci sehingga identitas responden bisa ditebak.
  - *Mitigasi:* Terapkan **FINOS CALM Security Controls** pada batas sistem: (a) hanya data agregat/terbuka yang boleh masuk ke mesin sintesis narasi eksternal; (b) modul *Statistical Disclosure Control* (ambang minimum responden per sel); (c) jalur pemrosesan lokal terisolasi untuk data sensitif.

### 3. Risiko Kualitas Data, Metodologi Statistik, & AI

- **`RISK-06` — Data Mentah Heterogen di Portal CKAN:**
  - *Skenario:* Dari audit 426 dataset Mempawah (`3.915` resource), format tersebar di `XLSX`, `CSV`, `xlsx`, `csv`, dan `XLS`, tanpa DataStore SQL dan dengan struktur kolom yang bervariasi antar tahun.
  - *Mitigasi:* Bangun `tabular-normalizer` deterministik dengan *schema inference* + *unit test* per format OPD, serta publikasikan *Data Quality Scorecard* agar OPD memperbaiki template di tahun berikutnya.

- **`RISK-07` — Halusinasi AI & Kesalahan Inferensi Statistik:**
  - *Skenario:* Coding Agent menyimpulkan kenaikan angka akibat perubahan definisi/cakupan sebagai lonjakan kasus nyata, atau mengagregasi/mendisagregasi sampel survei tanpa memperhatikan **RSE**, **DEFF**, dan sifat **nonprobability sampling**.
  - *Mitigasi:* Terapkan `EA-04`: injeksi wajib `statistical-guardrails` (aturan RSE ABS/StatCan dari modul Romantik v3) + verifikasi wajib dengan catatan `pakar-lapangan/` + peninjauan `[HYBRID]` oleh statistisi BPS/OPD sebelum publikasi resmi.

### 4. Risiko Teknis & Keamanan

- **`RISK-08` — Ketiadaan API Publik pada Sistem Tertentu (SIPD e-Walidata / SPESIAL) & WAF HTML:**
  - *Skenario:* Beberapa portal pemerintah (SIPD-RI, SPESIAL, SIMBATIK) memerlukan login SSO/Pemda dan tidak membuka API publik bebas token, sedangkan HTML JDIH/CKAN memakai WAF `aaPanel`.
  - *Mitigasi:* Pisahkan dalam model CALM antara **integrasi API otomatis** (`satudata.mempawahkab.go.id/api/3/action/*`, `data.kalbarprov.go.id/api/3/action/*`, `webapi.bps.go.id`, endpoint SDMX) dengan **antarmuka ekspor/impor resmi oleh operator berwenang** (`[HUMAN]` mengekspor CSV/XLSX dari SIPD e-Walidata/SPESIAL sesuai hak akses -> `[AGENT]` memproses lokal).

- **`RISK-09` — Kebocoran Kredensial API Key:**
  - *Mitigasi:* Wajibkan injeksi `BPS_WEBAPI_KEY` dan token lain melalui *environment variable* / secret manager saat runtime, serta larang keras penyimpanan secret di `GEMINI.md`, JSON CALM, maupun kode.

- **`RISK-10` — *Vendor Lock-in* Model AI:**
  - *Mitigasi:* Kontrak antar-modul dan aturan guardrails ditulis sebagai spesifikasi & tes deterministik di repositori (`VSA` + `FINOS CALM`), bukan bergantung pada prompt tertutup satu penyedia.

### 5. Risiko Adopsi & Pengukuran Dampak

- **`RISK-11` — *Insight* Tidak Terpakai oleh Pengambil Keputusan:**
  - *Mitigasi:* Sebelum menyusun kode analitik, lakukan *co-design* pertanyaan keputusan nyata bersama Kepala OPD/Bapperida/Bupati (terkait target RPJMD/RKPD/DPA) dan sajikan bukti angka + sumber + opsi intervensi terukur.

- **`RISK-12` — Dampak Terhadap EPSS & Pembinaan 2027 Tidak Terukur:**
  - *Mitigasi:* Kunci metrik baseline (EPSS 2024 `2,79` peringkat 1, hasil final EPSS 2026 menurut praktisi `2,90` peringkat 8, skor tahap pleno arsip `2,558` dengan `10 indikator Nilai 1` direkonsiliasi di `PH-0019T`, `TPSS TW III = 67,71%`, `426 dataset CKAN`) sejak hari pertama sehingga setiap kemajuan pada bukti dukung 2026–2027 menuju EPSS 2028 (`IPS >= 3,970` & perbaikan peringkat, `TPSS >= 99,09`) dapat diaudit secara kuantitatif.

### 6. Risiko Siklus Kerja & Beban Tambahan

- **`RISK-13` — Insight Berdiri Sendiri (*Orphan Insight*):**
  - *Skenario:* Paket insight dibuat dengan baik tetapi tidak dipakai karena tidak ada acara rutin tempat ia dibaca, atau karena OPD merasa harus membuka portal, mengisi form, atau menghadiri rapat tambahan.
  - *Mitigasi:* Terapkan `EA-09`. Setiap keluaran dipasangkan dengan kegiatan rutin bernilai *Ride Score* `>= 3` dan disajikan **di rapat yang sudah terjadwal** (mis. rapat TPID, Forum PD, Musrenbang). Ukur beban tambahan OPD dalam jam-orang per siklus (`PH-0019H`) dan hentikan keluaran yang melampaui target.

- **`RISK-14` — Terlewatnya Jendela Siklus (*Missed Window*):**
  - *Skenario:* Konektor dan dasbor selesai setelah RKPD ditetapkan (Juni) atau KUA-PPAS disepakati (Agustus), sehingga insight tidak dapat mempengaruhi anggaran tahun berikutnya, dan satu siklus penuh terbuang.
  - *Mitigasi:* Jadwalkan mundur (T-minus) dari tenggat pada [`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](../references/01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md). Dahulukan **Minimum Viable Insight** manual-assisted untuk jendela terdekat (Jan–Mar 2027), baru bangun konektor yang dibutuhkan MVI tersebut.

### 7. Risiko Respons, Etika Sasaran, Keterbukaan, dan Sponsor

- **`RISK-15` — Jawaban Tak Siap (*Unprepared Answer*):**
  - *Skenario:* Pimpinan bertanya mengapa indikator meleset, dan jawaban disusun dalam hitungan jam dari ingatan. Angka dikutip tanpa sumber, atau sebab disimpulkan dari satu pembanding.
  - *Mitigasi:* `EA-10`. Dosier indikator, struktur jawaban baku, aturan "T1 tidak memuat klaim sebab", dan latihan simulasi `PH-0041D` yang mengukur waktu jawab sebagai garis dasar.

- **`RISK-16` — Kesalahan Sasaran Desil (*Targeting Error*):**
  - *Skenario:* Pencocokan syarat desil dengan program bantuan menyisihkan rumah tangga yang berhak atau memasukkan yang tidak berhak. Data rumah tangga bocor ke luar enklave.
  - *Mitigasi:* Pilot hanya agregat, dengan batas sel minimum, di enklave BPS (`EA-02`). Keluaran bersifat sementara sampai cek lapangan dan musyawarah selesai. Dasar hukum dan hak akses pemrosesan DTSEN dikonfirmasi lebih dulu (`PH-0041C`).

- **`RISK-17` — Kecemasan Rilis (*Release Anxiety*):**
  - *Skenario:* OPD menahan data karena tidak tahu cara menjelaskan hasil tak terduga. Tanpa rilis, tidak ada umpan balik, sehingga tata kelola tidak membaik.
  - *Mitigasi:* Gerbang kesiapan rilis (`PH-0036C`): kartu data, label keandalan A/B/C, jawaban pertanyaan sulit, dan kebijakan revisi. Mulai dari pencegahan, lalu tata kelola.

- **`RISK-18` — Tanpa Sponsor atau Satu Sponsor (*Sponsor Dependency*):**
  - *Skenario:* Kolaborasi lintas kantor hanya terjadi bila pimpinan menginginkannya. Bila sponsor pindah atau tidak ada, inisiatif berhenti.
  - *Mitigasi:* Peta sponsor menurut peran, lembar bahan satu halaman untuk obrolan informal, dan catatan reaksi yang dikumpulkan manusia (`PH-0019Q`). Tidak diotomasi: percakapan informal tidak digantikan sistem.
- **`RISK-19` — Tekanan Efisiensi Fiskal & Kesenjangan Literasi Coding Agent:**
  - *Skenario:* Efisiensi anggaran yang memotong kegiatan hingga tunjangan membuat OPD tertekan bila target RPJMD dinilai tanpa melihat kapasitas dana (dan bahkan sempat membuat bukti rapat Forum SDI digantikan surat alasan efisiensi Inpres 1/2025). Sementara itu, memaksa 23 OPD non-teknis belajar Coding Agent akan menimbulkan penolakan, namun membiarkan Coding Agent hanya dijalankan satu orang di BPS memperparah ketergantungan tunggal (`RISK-18`).
  - *Mitigasi:* (a) Sandingkan data kapasitas fiskal (DJPK Kemenkeu & BPKAD, `PH-0013D`) secara deskriptif berdampingan dengan lintasan target RPJMD tanpa klaim sebab palsu (`RISK-07`), agar fokus diarahkan ke program *low-cost, high-impact*; (b) Terapkan model ***Hub-and-Spoke* Coding Agent** (`PH-0019Y`): BPS bersama fungsional **Prakom & Statistisi Diskominfo** mengoperasikan Coding Agent sebagai dapur produksi aman (`EA-02`, nol BNBA/PII), sedangkan 23 OPD cukup menerima hasil siap pakai yang menghemat jam kerja.
