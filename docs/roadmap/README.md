# Peta Jalan Implementasi Bernomor (`docs/roadmap/`)

Dokumen ini mengatur seluruh fase implementasi **Sistem Insight Nasional** secara bertahap dan terstruktur agar dapat berkembang hingga ratusan fase (`PH-0001` s.d. `PH-0100+`) tanpa kehilangan kejelasan eksekutor maupun kendali arsitektur.

---

## 1. Taksonomi Eksekutor (*Human vs Coding Agent*)

| Label | Arti & Batas Tanggung Jawab |
|---|---|
| **`[HUMAN]`** | Aktivitas koordinasi antar-manusia dan otoritas kelembagaan: rapat Forum Satu Data, lobi/advokasi ke pimpinan OPD, pembinaan tatap muka, penandatanganan PKS/SK, pengumpulan PDF internal/surat tugas, serta wawancara pakar. |
| **`[AGENT]`** | Aktivitas deterministik dan otomasi oleh Coding Agent: pemodelan & validasi FINOS CALM, ekstraksi PDF/slide/transkrip, audit API CKAN/WebAPI BPS/SDMX, pembangunan konektor, normalisasi data, pengujian paralel, dan generasi draf laporan insight. |
| **`[HYBRID]`** | Manusia menyediakan konteks lapangan/domain atau melakukan *review & sign-off* akhir; Coding Agent mengolah data + konteks menjadi artefak terukur. |

---

## 2. Daftar Gelombang (*Waves*) & Berkas Fase

Fase dikelompokkan dalam berkas terpisah di [`phases/`](phases/) (20–50 fase per berkas) agar tetap modular bagi pembaca manusia maupun konteks agen AI.

| Gelombang | Rentang Fase | Fokus Utama | Berkas Fase |
|---|---|---|---|
| **Wave 0 & 1** | `PH-0001` – `PH-0020` | Fondasi Konteks, CALM As-Is, Ingesti Dokumen Hukum/Pelatihan, & Audit Penuh 426 Dataset Mempawah | [`phases/0001-0020-fondasi-dan-ingesti-mempawah.md`](phases/0001-0020-fondasi-dan-ingesti-mempawah.md) |
| **Wave 2 & 3** | `PH-0021` – `PH-0050` | Desain CALM To-Be, Konektor SDMX/WebAPI BPS/CKAN, Normalizer, Expert Context Layer, & Pilot Insight OPD Mempawah | [`phases/0021-0050-sdmx-ckan-expert-insight-engine.md`](phases/0021-0050-sdmx-ckan-expert-insight-engine.md) |
| **Wave 4 & 5** | `PH-0051` – `PH-0100` | Kesiapan Koordinator Pembinaan Statistik Sektoral 2027, Otomasi Skor EPSS (38 Indikator), Desa Cantik (67 Desa/Kel), Replikasi Kalbar/Nasional, & Adaptasi RUU Statistik | [`phases/0051-0100-pembinaan-2027-desa-cantik-dan-skala-nasional.md`](phases/0051-0100-pembinaan-2027-desa-cantik-dan-skala-nasional.md) |
| **Wave 6+** | `PH-0101`+ | Template ekspansi fase lanjutan (AI forecasting, integrasi spasial BIG, interoperabilitas real-time SDMX) | [`phases/_template-phase-batch.md`](phases/_template-phase-batch.md) |

---

## 3. Aturan Transisi Antar-Fase

1. **CALM-First Rule:** Setiap fase yang mengubah arsitektur atau menambah layanan wajib memperbarui model di `architecture/` dan lulus `bun run calm:validate` sebelum kode ditulis.
2. **Evidence-First Rule:** Status `[x] DONE` hanya boleh diberikan setelah ada bukti verifikasi (file referensi terkurasi, output CLI, hasil tes, atau catatan berita acara manusia).
3. **Zero-Friction Handoff:** Setiap fase `[HUMAN]` harus mencantumkan artefak keluaran konkret yang menjadi pemicu fase `[AGENT]` berikutnya (misal: *"Simpan PDF Perbup 70/2020 ke `raw/` -> memicu `PH-0007` ekstraksi oleh Agent"*).
