# Peta Jalan Induk Implementasi (*Master Roadmap* `PH-0001` s.d. `PH-0120+`)

Peta jalan ini dirancang untuk perjalanan nyata **berbulan-bulan hingga lintas tahun (`2026 Q4 – 2028+`)** sampai tujuan puncak tercapai: **kesejahteraan masyarakat benar-benar terasa di tingkat mikro melalui program dan anggaran pemerintah daerah yang tepat sasaran**. Angka makro (kemiskinan, pengangguran, pertumbuhan ekonomi, IPM, stunting) dan skor evaluasi tata kelola data (**EPSS/IPS**, **TPSS**) bukan tujuan akhir, melainkan **cermin dan efek samping terukur** dari tepat sasarannya eksekusi program serta membaiknya kualitas data OPD dari hulu.

---

## 1. Realita Dua Kecepatan (*Dual-Track Execution Model*)

Pekerjaan tidak diurutkan secara linier buta karena ada dua jalur dengan kecepatan yang jauh berbeda:

| Jalur | Eksekutor & Tempo | Karakteristik Pekerjaan |
|---|---|---|
| **Jalur Cepat (`[AGENT]`)** | **Coding Agent (Pola *Hub-and-Spoke*)** *(Jam s.d. Beberapa Hari)* | Bahan bakar utama *low-cost, high-impact*: dioperasikan oleh **BPS Mempawah bersama Prakom & Statistisi Diskominfo** (`PH-0019Y`) untuk menghasilkan output siap pakai (deck 1-klik presentasi, lembar TPID, draf dokumen EPSS/SDI, audit API/DJPK, dosier, dan guardrail), sementara 23 OPD non-teknis cukup menerima hasilnya tanpa harus belajar terminal/coding agent (`RISK-19`). |
| **Jalur Panjang (`[HUMAN]`)** | **Arsitek Sistem / Manusia** *(Minggu s.d. Berbulan-bulan)* | Kerja sama lintas instansi & menunggu produk hukum: advokasi Forum SDI, membuka akses & ekspor **DSSD `SIPD-RI`**, pengurusan `BPS_WEBAPI_KEY` & Wilkerstat, wawancara 23 OPD, Pembinaan 2027, serta menunggu **PP Pelaksana UU SDI** dan **pengesahan RUU Statistik**. |
| **Titik Temu (`[HYBRID]` / `SYNC-GATE`)** | **Manusia + Coding Agent** *(Milestone Penyelarasan)* | Titik verifikasi bersama: pakar memvalidasi draf insight/arsitektur agen sebelum dipresentasikan ke pimpinan OPD, Bapperida, atau Bupati. |

---

## 1B. Prinsip Prioritas: *Sekali Dayung, Dua-Tiga Pulau Terlampaui*

Dua jalur kecepatan di atas menjawab **siapa** yang bekerja. Prinsip ini menjawab **apa yang dikerjakan lebih dulu**: keluaran yang menempel pada kegiatan rutin yang sudah wajib, berjadwal, dan berpenyelenggara, agar anggaran dan beban OPD mendekati nol (`EA-09`, [`GEMINI.md`](../../GEMINI.md) §7).

| Pertanyaan uji | Sumber jawaban |
|---|---|
| Kegiatan rutin apa yang ditunggangi, dan kapan tenggatnya? | [`peta-kegiatan-rutin-tunggangan.md`](../references/03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md) dan [`siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md`](../references/01-nasional/regulasi/siklus-perencanaan-penganggaran-dan-pelaporan-daerah.md) |
| Berapa *Ride Score* (`>= 3` wajib, `>= 4` didahulukan)? | Peta di atas, §1 |
| Berapa beban tambahan OPD (target `0` rapat/form/aplikasi baru, `<= 1` jam review)? | `PH-0019H` |

**Akibat pada urutan kerja (*Hilir → Hulu* & Efisiensi):**
1. **Penggerak bersama:** seluruh keluaran diarahkan agar kesejahteraan tidak hanya tampak pada angka makro, tetapi terasa secara mikro (`05-peta-titik-nyeri-dan-arah-nilai.md`), dengan menjawab realita efisiensi anggaran (`P7`, `RISK-19`) secara *low-cost, high-impact*.
2. **Validasi hilir lebih dulu (`PH-0019V`):** uji prototipe web 1-klik presentasi ([`07-prototipe-deck-insight.md`](../architecture/07-prototipe-deck-insight.md)) pada pemakai awal (Kepala BPS / perwakilan narasumber). Bila dinilai masuk akal dan bermanfaat, barulah dorongan perbaikan hulu bagi **BPKAD & DPMPTSP-UKM** digenjot untuk mengunci **bukti dukung 2026–2027 menuju EPSS 2028** (baseline EPSS 2024 `2,79` peringkat 1 → EPSS 2026 final `2,90` peringkat 8 `[praktisi]`).
3. **Jendela keras terdekat:** akhir **Desember 2026** (berakhirnya Rencana Aksi SDI 2024–2026 sekaligus batas tahun pertama bukti dukung 2026 EPSS 2028) dan **Januari–Maret 2027** (Renja, Musrenbang, LPPD/LKPJ, rapat TPID mingguan), sehingga `PH-0019Z`, `PH-0019Y`, `PH-0019V`, dan `PH-0019G` didahulukan sementara konektor generik `PH-0024`–`PH-0032` ditunda menjadi *on-demand*.

---

## 2. Visualisasi Garis Waktu Lintas Tahun (As-Is → To-Be → 2027 → 2028+)

```mermaid
flowchart LR
    subgraph W01["Wave 0-1: As-Is & Ingesti (2026 Q4 - 2027 Q1)"]
        A1["AGENT Cepat: CALM As-Is, 23 CKAN, SDSN JSON, 26 RPJMD, DJPK Fiskal, Profiling 3.915 file"]
        H1["HUMAN Panjang: BPS_WEBAPI_KEY, Ekspor DSSD SIPD, JDIH WAF, Wawancara Awal OPD"]
        SG1["SYNC-GATE 1: Baseline As-Is Final & Daftar Gap"]
        A1 --> SG1
        H1 --> SG1
        R1["MVI di acara rutin Jan-Mar 2027 (Wave 1B)"] --> SG1
    end

    subgraph W23["Wave 2-3: CALM To-Be, DB Sentral PostgreSQL, Bulk Ingest Hulu, & Pilot Insight (2027 Q1 - Q2)"]
        A2["AGENT Cepat: CALM To-Be & PostgreSQL/sin [SELESAI], Watermark last_update & Bulk Ingest DSSD/CKAN/BPS (PH-0031C), Guardrail, & 6 Pilot Engine"]
        H2["HUMAN Panjang: Deploy Coolify ThinkStation Autodeploy (PH-0031B), Review Hukum To-Be, Konteks Pakar Lokus, Forum SDI"]
        SG2["SYNC-GATE 2: Sign-off Pilot Insight oleh Kepala OPD & Bapperida"]
        A2 --> SG2
        H2 --> SG2
    end

    subgraph W45["Wave 4-5: Pembinaan 2027, Lokus Emas 2028 & Desa (2027 Q2 - 2028)"]
        A3["AGENT Cepat: EPSS Evidence Mapper 38 Indikator, Scorecard 23 OPD, Pipeline 67 Desa"]
        H3["HUMAN Panjang: Koordinator PSS 2027, Pembinaan 4 OPD LK-01, Pendampingan BPKAD & DPMPTSPKUKM, Desa Cantik"]
        SG3["SYNC-GATE 3: Penilaian EPSS 2028, Target TPSS 99,09, & Replikasi Kalbar"]
        A3 --> SG3
        H3 --> SG3
    end

    subgraph W6["Wave 6: Horizon Hukum UU SDI & RUU Statistik (Berjalan Lintas Tahun)"]
        H4["HUMAN / REGULATOR: Terbit PP Pelaksana UU SDI & Pengesahan RUU Statistik"]
        A4["AGENT Cepat: Update actor-registry, Kontrol DDN/SRN, CALM To-Be v2, Konektor SDMX Nasional"]
        SG4["SYNC-GATE 4: Institusionalisasi Nasional Multi-Daerah"]
        H4 --> A4 --> SG4
    end

    SG1 --> W23
    SG2 --> W45
    SG3 --> SG4
```

---

## 3. Indeks Gelombang (*Waves*) & Berkas Fase

| Gelombang | Rentang Fase | Fokus & Tujuan Terukur | Berkas Fase |
|---|---|---|---|
| **Wave 0 & 1** | `PH-0001` – `PH-0020` | **Kondisi As-Is Penuh, Ingesti, & Wave 1B (Kegiatan Rutin, Prototipe Deck, *Hub-and-Spoke* Coding Agent, & Quick-Win Bukti 2026, `PH-0019B`–`PH-0019Z`):** Regulasi, audit CKAN, data fiskal DJPK (`P7`), crosswalk 10-digit, prototipe deck 1-klik & ujinya (`PH-0019U`–`PH-0019V`), kemitraan Prakom/Statistisi Diskominfo (`PH-0019Y`), paket 5 dokumen EPSS (`PH-0019Z`), & MVI acara rutin (`SYNC-GATE 1`). | [`phases/0001-0020-fondasi-dan-ingesti-mempawah.md`](phases/0001-0020-fondasi-dan-ingesti-mempawah.md) |
| **Wave 2 & 3** | `PH-0021` – `PH-0050` | **Arsitektur CALM To-Be, Database Sentral PostgreSQL + CLI/Backend `sin`, Bulk Ingest Hulu + Cek `last_update`, & Pilot Insight:** `architecture/to-be/` & `timeline` (`PH-0022` selesai), DB sentral PostgreSQL 16 JSONB + CLI `sin` + `sin-server` (`PH-0031` selesai), deploy Coolify ThinkStation GitHub App autodeploy (`PH-0031B`), mekanisme cek `last_update` (`source_watermarks`) & bulk ingest DSSD/Bank Oneda/BPS (`PH-0031C`), `expert-context.schema.json`, *Golden Evals*, & 6 Pilot Insight (`SYNC-GATE 2`). | [`phases/0021-0050-sdmx-ckan-expert-insight-engine.md`](phases/0021-0050-sdmx-ckan-expert-insight-engine.md) |
| **Wave 4 & 5** | `PH-0051` – `PH-0100` | **Koordinator Pembinaan 2027, Lokus Emas 2028, & Skala Regional:** Otomasi eviden 38 indikator EPSS (`20501`/`20502`/`30302`/`20302`), pengawalan TPSS `99,09`, perluasan ke 9 Kecamatan & 67 Desa/Kelurahan (*Desa Cantik*), serta replikasi se-Kalimantan Barat (`SYNC-GATE 3`). | [`phases/0051-0100-pembinaan-2027-desa-cantik-dan-skala-nasional.md`](phases/0051-0100-pembinaan-2027-desa-cantik-dan-skala-nasional.md) |
| **Wave 6** | `PH-0101` – `PH-0120+` | **Adaptasi Produk Hukum Baru & Skala Nasional:** Integrasi aturan pelaksana **UU SDI (pasca-6 Okt 2026)** & **RUU Statistik (BDSN/DDSN/SISNAS/SRN)** ke dalam **CALM To-Be v2**, SDMX penuh, dan tata kelola permanen (`SYNC-GATE 4`). | [`phases/0101-0120-evolusi-hukum-sdi-ruu-statistik-dan-institusionalisasi.md`](phases/0101-0120-evolusi-hukum-sdi-ruu-statistik-dan-institusionalisasi.md) |
| **Wave 7** | `PH-0121` – `PH-0130` | **Kesejahteraan Mikro, Anti-Kebocoran Enklave, & Dashboard 5+1:** Pengisian celah indikator hulu (median pengeluaran riil, 40% terbawah, Rasio Palma, hampir miskin `1,2–1,5× GK`, upah riil/setengah pengangguran/BPJS TK, graduasi desil DTSEN, Indeks Desa 6 dimensi, omzet UMKM SE2026 & KUR OJK, IPEI Bappenas, & IPH harian SP2KP) untuk evaluasi RPJMD/LKPJ (`SYNC-GATE 5`). | [`phases/0121-0130-kesejahteraan-mikro-enklave-dan-dashboard-5plus1.md`](phases/0121-0130-kesejahteraan-mikro-enklave-dan-dashboard-5plus1.md) |
| **Wave 8** | `PH-0131` – `PH-0140` | **Autentikasi End-to-End, Portal Pengembang API Key v2, & Konsol Admin:** Standar industri OWASP API Top 10 & NIST SP 800-63B (`ADR-0006`): Argon2id, sesi server-side + CSRF, kunci v2 ber-checksum CRC32, rotasi *grace period*, IP allowlist, cakupan granular, pemulihan sandi, tiket insiden/banding, audit log imutabel, portal `/akun`, konsol `/admin/akses`, & CLI `sin auth`. | [`phases/0131-0140-auth-developer-portal-api-key-dan-admin.md`](phases/0131-0140-auth-developer-portal-api-key-dan-admin.md) |
| **Ekspansi** | `PH-0141+` | Template penambahan gelombang lanjutan. | [`phases/_template-phase-batch.md`](phases/_template-phase-batch.md) |

---

## 4. Aturan Transisi & Disiplin Eksekusi
1. **Jangan Biarkan Jalur Agen Menganggur:** Jika fase `[HUMAN]` tertahan berbulan-bulan (misal menunggu ekspor DSSD SIPD atau PP UU SDI), Coding Agent langsung mengeksekusi fase `[AGENT]` yang tidak bergantung padanya (menggunakan data terbuka CKAN + WebAPI/DJPK + RPJMD + SDSN JSON) dengan *mock/stub dilarang keras* — sumber tertutup dimodelkan melalui antarmuka kontrak eksplisit.
2. **CALM-First Rule:** Setiap perubahan struktur layanan atau batas privasi wajib memperbarui model di `architecture/` dan lulus `bun run calm:validate` sebelum kode implementasi ditulis.
3. **Alat Ukur Objektif sebagai Syarat Selesai (`[x]`):** Tidak ada fase dinyatakan selesai tanpa bukti terukur (berkas terkurasi, skor kualitas data, hasil uji paralel, atau berita acara forum manusia).
4. **Tunggangi, Jangan Tambah (`EA-09`) & *Demand-Driven*:** Fase atau slice baru wajib menyebut kegiatan rutin yang ditunggangi, pemakai bernama (peran), tanggal pakai, dan *Ride Score* `>= 3`. Fase yang memerlukan portal, form, atau rapat baru bagi OPD ditolak atau didesain ulang. Konektor generik (`PH-0024`–`PH-0032`) hanya dipatenkan setelah ditarik kebutuhan nyata dari uji hilir (`PH-0019V`/`PH-0019G`).
5. **Aturan Berhenti / Pivot (`06` §6 & `07` §8):** Jika uji pemakai awal gagal (3 kesempatan berturut-turut tanpa tanggapan atau dinilai tidak berguna), hentikan penambahan fitur/konektor baru dan ubah bentuk keluaran bersama pemakai sebelum menekan perbaikan hulu.
