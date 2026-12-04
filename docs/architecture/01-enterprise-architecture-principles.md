# Prinsip Arsitektur Enterprise (*Enterprise Architecture Principles*)

Dokumen ini menetapkan **10 Prinsip Arsitektur Enterprise** (disusun mengikuti struktur **TOGAF ADM**: *Statement, Rationale, Implications* serta selaras dengan **UN Fundamental Principles of Official Statistics**, **Arsitektur SPBE Nasional Perpres No. 132/2022**, **UU Satu Data Indonesia**, dan **UU No. 27/2022 tentang PDP**). Seluruh desain model CALM (As-Is maupun To-Be) dan implementasi kode wajib tunduk pada prinsip-prinsip ini.

---

## Ringkasan Prinsip

| Kode | Nama Prinsip | Fokus Utama |
|---|---|---|
| `EA-01` | Data Resmi sebagai Aset Publik Terpercaya | Tata kelola siklus hidup & akuntabilitas sumber |
| `EA-02` | Klasifikasi Aset Data & Privasi Sejak Desain (*Privacy by Design*) | Kepatuhan UU PDP 27/2022, UU KIP 14/2008, & *Disclosure Control* |
| `EA-03` | Interoperabilitas Standar Terbuka & Kode Referensi Tunggal | SDMX + SDSN + Kode Wilayah Kemendagri/BPS; anti-input ganda |
| `EA-04` | Analitik Berpasangan Konteks Pakar (*Context-Paired Insights*) | Guardrails RSE/DEFF/sampling melawan halusinasi AI |
| `EA-05` | Berbagi Data Tanpa Friksi Birokrasi & Jalur Akses Resmi | Pemanfaatan Perbup Mempawah 71/2020 Ps. 17 & larangan bypass WAF |
| `EA-06` | Ketahanan terhadap Evolusi Wilayah, SOTK, & Regulasi | `entity_id` kanonis + validitas temporal (UU SDI & RUU Statistik) |
| `EA-07` | Pengembalian Nilai Terukur ke Produsen Data | *Virtuous cycle* Insight -> perbaikan GSBPM -> kenaikan EPSS/TPSS |
| `EA-08` | *Architecture-as-Code* & Verifikasi Berbasis Bukti | FINOS CALM Guardrails (`calm validate --strict`) sebelum coding |
| `EA-09` | *Sekali Dayung*: Tunggangi Kegiatan Rutin, Biaya Marginal Mendekati Nol | Setiap keluaran menempel pada kegiatan wajib berjadwal dan menjawab minimal dua sasaran |
| `EA-10` | *Siap Ditanya*: Jawaban Disiapkan Sebelum Pertanyaan Datang | Indikator yang pasti ditanyakan pimpinan punya dosier, label keandalan, dan jawaban standar |

---

## Detail Prinsip Arsitektur

### `EA-01`: Data Resmi sebagai Aset Publik Terpercaya (*Data is an Authoritative Public Asset*)
- **Statement:** Seluruh data statistik dasar, statistik sektoral OPD/desa, dan data administrasi daerah dikelola sebagai aset publik strategis dengan pemilik (*Data Steward / Produsen Data*), jadwal rilis, dan garis silsilah (*data lineage*) yang jelas.
- **Rationale:** Tanpa kepemilikan dan silsilah yang jelas, data tercecer di file Excel pribadi dan tidak pernah dipercaya pimpinan daerah untuk pengambilan keputusan (amanat UU 16/1997 & UU Satu Data Indonesia).
- **Implications:** Setiap dataset yang masuk ke mesin analitik wajib menyimpan metadata asal (`entity_id` OPD, URL resource CKAN/WebAPI BPS, tanggal unduh, dan versi).

### `EA-02`: Klasifikasi Data & Pelindungan Privasi Sejak Desain (*Privacy & Disclosure Control by Design*)
- **Statement:** Sistem memisahkan secara tegas data **Terbuka**, **Terbatas**, dan **Tertutup** (UU SDI & UU KIP), serta melarang pemrosesan atau pemaparan data mikro individu (PII) ke layanan AI eksternal maupun publikasi terbuka (UU No. 27/2022 tentang PDP & Inpres 4/2025 DTSEN).
- **Rationale:** Penggabungan dataset lintas sektor (misal kesehatan + bansos/DTSEN + kependudukan) dapat memicu risiko *re-identification*. Selain melanggar UU PDP dan kerahasiaan statistik UU 16/1997, kebocoran data akan menghancurkan kepercayaan OPD terhadap sistem.
- **Implications:**
  - *Statistical Disclosure Control* wajib diterapkan pada seluruh keluaran analitik (minimum agregasi sel, supresi sel berfrekuensi terlalu kecil).
  - Data mikro terbatas/tertutup (jika diizinkan secara hukum untuk analisis internal) wajib diproses secara lokal/terenkripsi tanpa mengirim baris data individu ke model AI publik.

### `EA-03`: Interoperabilitas Standar Terbuka & Kode Referensi Tunggal (*Single Source, Open Standards, Once-Only Principle*)
- **Statement:** Pertukaran data antar sistem menggunakan standar terbuka yang terbaca mesin (**SDMX**, JSON/API, CSV/Parquet terstandar) dan disatukan melalui **Kode Referensi tunggal** (Kode Wilayah Kemendagri/BPS, KBLI, Klasifikasi Baku) serta konsep **SDSN / INDAH**.
- **Rationale:** Di lapangan, OPD menghadapi fragmentasi platform (Bank Oneda CKAN, **SIPD e-Walidata**, INDAH, ROMANTIK, SPESIAL). Prinsip *Once-Only* menuntut sistem menjembatani platform tersebut lewat adaptor semantik daripada memaksa OPD mengetik ulang data berkali-kali.
- **Implications:** Arsitektur To-Be wajib menyediakan adaptor kanonis yang menyelaraskan skema SIPD e-Walidata (DSSD), CKAN Bank Oneda, WebAPI BPS, dan SDMX ke dalam satu kamus dimensi bersama.

### `EA-04`: Analitik Berpasangan Konteks Pakar (*Context-Paired & Guardrailed Analytics*)
- **Statement:** Coding Agent dilarang menghasilkan klaim kebijakan, tren, atau inferensi populasi semata-mata dari angka mentah tanpa menyertakan konteks pakar lapangan serta validasi batasan metodologi statistik (probability vs nonprobability sampling, RSE, DEFF, *break in series*).
- **Rationale:** AI generatif rentan terhadap *spurious correlation*, salah tafsir perubahan cakupan pencatatan sebagai kejadian riil, atau memaksa disagregasi sampel kabupaten ke tingkat desa yang secara statistik tidak andal (modul Pelatihan Romantik v3).
- **Implications:** Setiap pipeline *Insight Synthesizer* wajib membaca catatan `pakar-lapangan/` dan metadata `MS-Keg/Var/Ind` sebagai *hard guardrail* sebelum menyusun narasi insight.

### `EA-05`: Berbagi Data Tanpa Friksi Birokrasi melalui Jalur Resmi (*Zero-Friction Authorized Access*)
- **Statement:** Integrasi data antar-instansi pemerintah memaksimalkan hak akses terbuka tanpa biaya dan tanpa MoU/PKS sesuai ketentuan hukum yang berlaku (Perbup Mempawah No. 71/2020 Pasal 17), serta hanya menggunakan endpoint API resmi atau berkas yang diserahkan secara sah.
- **Rationale:** Birokrasi MoU per dataset sering memperlambat integrasi bertahun-tahun, sementara teknik *scraping* yang mem-bypass WAF/anti-bot melanggar tata kelola keamanan pemerintah dan rapuh terhadap perubahan UI.
- **Implications:** Konektor sistem hanya mengakses endpoint JSON terdokumentasi (CKAN `/api/3/action/*`, WebAPI BPS, endpoint SDMX), sedangkan dokumen di balik WAF HTML (seperti JDIH daerah tertentu) diunduh melalui jalur resmi atau operator manusia.

### `EA-06`: Ketahanan terhadap Evolusi Wilayah, SOTK, & Regulasi (*Anti-Fragile Governance Architecture*)
- **Statement:** Struktur data, model arsitektur, dan repositori dikunci pada `entity_id` kanonis yang disertai atribut masa berlaku temporal (`valid_from`, `valid_to`, `replaced_by`), terpisah dari nama instansi/wilayah yang dapat berubah.
- **Rationale:** Pemekaran desa/kecamatan/kabupaten/provinsi, perubahan nomenklatur OPD (mis. Bappeda -> Bapperida) atau kecamatan (Siantan -> Jongkat), pengesahan **UU Satu Data Indonesia (2026)**, dan pembahasan **RUU Statistik** adalah kepastian jangka panjang.
- **Implications:** Perubahan hukum atau SOTK cukup memperbarui `actor-registry.json`, menambah dokumen di `docs/references/`, dan menambahkan *moment* baru di `calm timeline` tanpa refactoring inti aplikasi.

### `EA-07`: Pengembalian Nilai Nyata ke Produsen Data (*Value-First Adoption Loop*)
- **Statement:** Setiap konsumsi data OPD harus mengembalikan dua nilai konkret kepada OPD tersebut: (1) **Insight operasional/kebijakan** untuk pimpinan OPD/Kepala Daerah, dan (2) **Rekomendasi spesifik perbaikan proses bisnis GSBPM & bukti dukung EPSS/TPSS**.
- **Rationale:** Kepatuhan administratif (EPSS/ROMANTIK/INDAH) sering dianggap beban oleh OPD. Ketika OPD melihat datanya langsung menjadi bahan keputusan anggaran atau program prioritas, motivasi memperbaiki kualitas data di hulu muncul secara alami.
- **Implications:** Setiap paket keluaran sistem menyertakan *OPD Data Quality Scorecard* yang dipetakan ke 38 indikator EPSS (khususnya `20201`, `20501`, `20502`, `30302`) dan 21 kelompok aliran data SPESIAL.

### `EA-08`: *Architecture-as-Code* & Pengiriman Berbasis Bukti (*CALM-First & Evidence-First*)
- **Statement:** Seluruh batas sistem, antarmuka, alur data, dan kontrol kepatuhan didefinisikan sebagai kode deklaratif di **FINOS CALM**, diverifikasi ketat (`calm validate --strict`), sebelum implementasi perangkat lunak ditulis dengan *Vertical Slice Architecture* (VSA) + uji otomatis.
- **Rationale:** Mencegah AI Coding Agent menulis layanan ad-hoc yang melanggar keamanan, tata kelola, atau batas regulasi pemerintah.
- **Implications:** `calm validate --strict` menjadi *exit gate* wajib di CI maupun alur kerja agen.

### `EA-09`: *Sekali Dayung, Dua-Tiga Pulau Terlampaui* (Tunggangi Kegiatan Rutin, Biaya Marginal Mendekati Nol)
- **Statement:** Setiap keluaran sistem wajib menempel pada **kegiatan rutin yang sudah diwajibkan, berjadwal, dan berpenyelenggara**, serta menjawab minimal **dua sasaran sekaligus** (IPS/EPSS, TPSS, target RPJMD, inflasi/TPID, LPPD/LKPJ, `SE2026`/`DTSEN`). Pembagian kerja hibrida: coding agent menyiapkan, manusia memvalidasi dan membawa ke rapat yang sudah terjadwal.
- **Rationale:** OPD sudah menanggung input ganda (`RISK-01`); setiap rapat, aplikasi, atau form baru menurunkan adopsi dan menaikkan biaya. Hukum sudah menetapkan siklus dan tenggat (`Permendagri 86/2017`, `PP 12/2019`, `PP 13/2019`), dan IPS sudah menjadi indikator RKPD urusan statistik (`Permendagri 14/2026`), sehingga pembuktian nilai dapat dilakukan di dalam jalur yang sudah dibiayai.
- **Implications:**
  - Setiap fase atau slice di roadmap menyebut kegiatan rutin yang ditunggangi dan *Ride Score* `>= 3` dari [`peta-kegiatan-rutin-tunggangan.md`](../references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md).
  - Dilarang: portal atau aplikasi baru, rapat khusus untuk menyajikan insight, form input baru bagi OPD, dan konektor penuh tanpa konsumen yang punya tenggat.
  - Urutan pembangunan mengikuti tenggat konsumen, bukan kelengkapan arsitektur.
  - Biaya diukur sebagai jam-orang tambahan per OPD per siklus (target `<= 1` jam review; **belum terukur**, diukur lewat `PH-0019H`).

### `EA-10`: *Siap Ditanya* (Jawaban Disiapkan Sebelum Pertanyaan Datang)
- **Statement:** Untuk setiap indikator yang pasti ditanyakan pimpinan, DPRD, atau Gubernur (target RPJMD, inflasi, kemiskinan, pengangguran), sistem menyimpan **dosier** yang berisi cara indikator diukur, ketidakpastiannya, faktor pengaruh, dan jawaban standar, sehingga jawaban cepat tidak bergantung pada ingatan satu orang.
- **Rationale:** Tuntutan penjelasan capaian indikator punya pijakan hukum yang berulang (`PP 13/2019` Pasal 16, 31, 32), dan pengalaman lapangan menunjukkan jawaban sering disusun setelah ditanya (lihat [`05-peta-titik-nyeri-dan-arah-nilai.md`](05-peta-titik-nyeri-dan-arah-nilai.md)). Ketidakpastian estimasi kabupaten harus terlihat sejak awal supaya "belum bisa dibedakan dari fluktuasi sampling" tidak disalahbaca sebagai "tidak tercapai".
- **Implications:**
  - Dosier dibangkitkan dari Tabel 3.3 RPJMD, bagian otomatis dijaga oleh `dossier-freshness`, bagian pakar diisi BPS dan tidak pernah ditimpa mesin.
  - Jawaban cepat mengikuti struktur baku di [`protokol-12-jam.md`](../references/03-kabupaten-kota/61.02-mempawah/respons-cepat/protokol-12-jam.md). Hipotesis ditandai, dan klaim sebab dilarang tanpa rancangan kausal (`RISK-07`).
  - Dosier berstatus `kerangka` belum boleh dipakai sebagai dasar jawaban. Status `terisi` mensyaratkan seluruh bagian pakar terisi.
