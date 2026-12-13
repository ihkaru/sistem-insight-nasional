# Fase `PH-0101` – `PH-0120+`: Adaptasi Produk Hukum Baru (UU SDI & RUU Statistik) & Institusionalisasi Nasional

**Rentang Waktu Estimasi:** Bulan 12–24+ *(Mengikuti jadwal penetapan regulasi pemerintah & DPR RI)*  
Gelombang ini dirancang khusus untuk pekerjaan jangka panjang yang **bergantung pada rilis produk hukum negara dan kebijakan kementerian/lembaga**, serta memastikan repositori tetap adaptif tanpa menulis ulang arsitektur dari nol.

---

## Wave 6: Horizon Regulasi Baru & Transformasi Tata Kelola Data Nasional

- [x] **`PH-0101` `[HUMAN - Pemantauan Hukum]`** Arsipkan naskah resmi **UU Nomor 28 Tahun 2026 tentang Satu Data Indonesia** (`LNRI 2026 No. 183 / TLNRI No. 7223`, berlaku 3 November 2026; mencabut Perpres 39/2019, 82/2023, 83/2025 per Ps. 139) -> memicu **`PH-0102` `[AGENT]`** pembaruan tabel pasal di `kerangka-hukum-ssn-sdi.md`, FINOS CALM, dan katalog NIST OSCAL 38 indikator EPSS. *(selesai `2026-12-10`)*
- [ ] **`PH-0103` `[HUMAN - Menunggu Regulasi]`** Kumpulkan **Peraturan Pemerintah / Peraturan Pelaksana UU SDI** (khususnya ketentuan operasional **Data Dasar Nasional [DDN]**, struktur lembaga penyelenggara SDI yang baru, serta mekanisme akses data **Terbuka / Terbatas / Tertutup**).
- [x] **`PH-0104` `[AGENT - Cepat]`** Perbarui **FINOS CALM Controls & Security Classification Engine** pada `architecture/to-be/` agar setiap dataset dan *insight output* diberi label akses deterministik (`TERBUKA`, `TERBATAS`, `TERTUTUP`) sesuai UU SDI & UU PDP 27/2022. *(selesai `2026-12-06`)*
- [ ] **`PH-0105` `[HUMAN - Menunggu Legislasi]`** Pantau pembahasan & pengesahan **RUU Perubahan atas UU No. 16 Tahun 1997 tentang Statistik** di DPR RI (revisi dari Draft I Baleg 2025 terkait perubahan BPS -> **BDSN**, pembentukan **DDSN**, **SISNAS**, dan status **Statistik Resmi Negara [SRN]**).
- [ ] **`PH-0106` `[AGENT - Cepat]`** **Adaptasi Anti-Rapuh Pasca-Pengesahan RUU Statistik:** Perbarui *display label* & dasar hukum di `actor-registry.json` (`nat-stat-authority` dari BPS ke BDSN jika disahkan tanpa memutus `entity_id`), susun **`architecture/to-be/v2/`** + `calm timeline` dari v1 ke v2, dan lulus `calm validate --strict`.
- [x] **`PH-0107` `[AGENT]`** Bangun modul **SRN Compliance & 2-Month Release Watcher** selaras amanat RUU Statistik (memantau kesiapan metadata/sinopsis kegiatan untuk status SRN dan tenggat diseminasi). *(selesai `2026-12-06`)*
- [ ] **`PH-0108` `[HYBRID]`** **Integrasi Penuh Ekosistem DTSEN & GovTech (Pasca-UU 28/2026; eks Perpres 82/2023):** Sinkronkan jalur data agregat/de-identifikasi DTSEN (Inpres 4/2025) & portal layanan digital pemerintah nasional sesuai UU No. 28 Tahun 2026 (yang mencabut Perpres 82/2023 per Ps. 139) untuk analitik lintas kemiskinan dan perlindungan sosial tanpa pernah mengekspos data mikro mentah ke LLM publik.
- [ ] **`PH-0109` – `PH-0115` `[HUMAN / HYBRID]`** **Pelembagaan & Replikasi Skala Nasional:** Terbitkan paket pedoman adopsi lintas BPS Provinsi / Kab/Kota dan Walidata Pemda se-Indonesia (template cepat `setup-region` di repo: tambahkan folder `02-provinsi/<kode>` + `03-kabupaten-kota/<kode>` + `actor-registry` -> siap berjalan di atas mesin analitik yang sama).
- [ ] **`PH-0116` – `PH-0120` `[HYBRID - Synchronization Gate 4]`** **Audit Maturitas Akhir & Evaluasi Dampak Multi-Tahun (`2028+`):** Evaluasi menyeluruh efektivitas *Sistem Insight Nasional* berdasarkan tren kenaikan skor **IPS EPSS**, capaian **TPSS**, keterukuran dampak kebijakan daerah pada **RPJMD 2025–2029**, serta adopsi di kabupaten/kota mitra.
