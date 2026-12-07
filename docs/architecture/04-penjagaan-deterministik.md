# Kebijakan Penjagaan Deterministik (Pre-Commit vs Bukan)

Dokumen ini menjawab satu pertanyaan: **guard mana yang layak menahan commit, dan mana yang tetap deterministik tetapi tidak boleh menahan commit.** Daftar lengkapnya ada di [`guard-registry.json`](guard-registry.json) dan tabel di bawah dihasilkan darinya (`bun run guards:docs`). Registri itu sendiri diaudit: guard pre-commit yang bergantung jaringan atau jam akan membuat commit gagal.

## 1. Tiga Pertanyaan Penentu

1. **Apakah hasilnya murni fungsi isi repo?** Bila bergantung pada jaringan atau tanggal, hasilnya bisa berubah tanpa ada yang menyentuh repo. Menahan commit karena itu adalah kesalahan desain, jadi guard itu masuk tier `scheduled` dan hanya melapor.
2. **Apakah murah?** Guard pre-commit harus cepat (milidetik sampai beberapa detik) atau bersyarat pada berkas yang di-stage. Yang butuh browser atau puluhan detik masuk tier `ci`.
3. **Apakah kegagalannya hampir selalu berarti kesalahan nyata?** Bila tidak, jadikan peringatan, bukan error, supaya guard tidak dilatih untuk diabaikan.

## 2. Daftar Guard

Tier `pre-commit` menahan commit. Tier `ci` dijalankan di CI. Tier `scheduled` berjalan terjadwal dan melapor.

<!-- guards:begin -->
| Guard | Tier | Jaringan | Jam | Perintah | Alasan |
|---|---|:-:|:-:|---|---|
| `calendar-integrity`: Kalender tenggat: skema, bukti kutipan verbatim, rujukan aktor dan roadmap, serta kesegaran Markdown turunan | pre-commit | tidak | tidak | `drift:calendar` | Kalender hanya bernilai bila tiap tenggat bisa dibuktikan. Murni fungsi isi repo, tidak membaca jam. |
| `calm-actor-ids-and-sync`: Aktor CALM berakhiran entity_id yang ada di actor-registry | pre-commit | tidak | tidak | `drift:calm` | Menjaga ID kanonis lintas dokumen dan model. |
| `calm-diagram-safety`: Karakter yang pernah merusak render Mermaid pada nama node dan deskripsi | pre-commit | tidak | tidak | `drift:calm_diagram_safety` | Menangkap kegagalan render saat commit tanpa perlu browser. Pemeriksa penuhnya ada di tier ci. |
| `calm-validate-strict`: calm validate --strict atas seluruh model arsitektur dan linimasa | pre-commit (bersyarat: architecture/ staged) | tidak | tidak | `script:calm:validate` | Deterministik tetapi memakan beberapa detik, sehingga hook menjalankannya penuh (`calm:validate:all`) saat berkas architecture/ di-stage. |
| `data-source-attribution`: Setiap grafik SVG/bar, tabel data UI/Markdown, & diagram CALM wajib menyertakan atribusi sumber eksplisit (`source: string` non-opsional) | pre-commit (bersyarat: docs, .agents, .claude, architecture, crates/sin-server/resources/, atau charts.rs staged) | tidak | tidak | `drift:attribution` | Mencegah grafik atau tabel tanpa sumber data lolos ke publik (standar ONS/GOV.UK & make illegal states unrepresentable). Pemakai: Pimpinan Daerah, DPRD, BPS & Walidata Diskominfo (2026-12-07). |
| `deck-html-freshness`: Berkas presentasi sama dengan hasil render dari model dan templat | pre-commit (bersyarat: prototype/ atau slice insight-deck staged) | tidak | tidak | `script:deck:html-check` | Murni fungsi isi repo. Presentasi yang tayang ke publik tidak boleh berbeda dari model yang diaudit. |
| `deck-model-freshness`: Model deck sama dengan hasil hitung dari snapshot data, tabel RPJMD, dan fakta EPSS | pre-commit (bersyarat: snapshot, tabel RPJMD, fakta EPSS, atau slice insight-deck staged) | tidak | tidak | `script:deck:check` | Murni fungsi isi repo dan cepat. Mencegah angka di deck memakai model yang basi terhadap sumbernya. |
| `derived-facts`: Angka yang dikutip di dokumen sama dengan hasil hitung dari model dan berkas | pre-commit | tidak | tidak | `drift:facts` | Angka basi pernah lolos (jumlah aktor, jumlah SVG). Dicek dengan hitung ulang. |
| `dossier-freshness`: Dosier indikator: bagian otomatis sama dengan hasil generator, tidak ada berkas yatim, dan status terisi tidak menyisakan placeholder | pre-commit (bersyarat: dosier, tabel RPJMD, katalog WebAPI, atau slice dossier staged) | tidak | tidak | `script:dossier:check` | Murni fungsi isi repo dan cepat (puluhan milidetik). Mencegah dosier memuat target atau kandidat variabel yang basi terhadap tabel RPJMD dan katalog WebAPI. |
| `evidence-data`: Berkas data bersumber hukum mengutip teks arsip secara verbatim | pre-commit | tidak | tidak | `drift:evidence` | Menolak angka yang dinisbatkan ke regulasi yang teksnya tidak memuat angka itu. |
| `markdown-links`: Tautan relatif dan anchor Markdown harus menunjuk target yang ada | pre-commit | tidak | tidak | `drift:markdown_links` | Rujukan silang mudah patah saat berkas dipindah dan murah dicek. |
| `references-provenance`: PDF raw wajib punya ekstraksi non-kosong dan tercatat di katalog | pre-commit | tidak | tidak | `drift:references` | Menjaga setiap klaim hukum bisa ditelusuri ke teks arsip. |
| `roadmap-integrity`: ID PH unik, urut, bertag eksekutor, dan tercantum di indeks roadmap | pre-commit | tidak | tidak | `drift:roadmap` | Penomoran roadmap mudah rusak oleh suntingan tangan. |
| `root-docs-size`: GEMINI.md maksimal 100 baris dan memuat rujukan wajib | pre-commit | tidak | tidak | `drift:root_docs` | Mencegah konteks agen membengkak. |
| `secret-and-local-path-leak`: Blokir kunci API, token, dan path mesin lokal pada berkas teks staged | pre-commit | tidak | tidak | `hook:pre-commit` | Tidak dapat dibatalkan setelah masuk riwayat git, jadi harus ditahan sebelum commit. |
| `skill-mirror-sync`: .claude/skills identik dengan .agents/skills | pre-commit | tidak | tidak | `drift:skill_mirror` | Dua salinan yang harus sama mudah menyimpang. Perbaikan satu perintah: bun run skills:sync. |
| `staged-json-and-size`: JSON staged harus valid dan tiap berkas maksimal 25 MB | pre-commit | tidak | tidak | `hook:pre-commit` | Murah, hanya memeriksa berkas yang di-stage, dan hampir tidak pernah salah. |
| `ui-file-size-gate`: Batasi setiap berkas UI Inertia/Svelte/CSS/TS di crates/sin-server/resources agar maksimal 300 baris (UI-01) | pre-commit (bersyarat: crates/sin-server/resources/, public/, atau check-ui-file-limits.ts staged) | tidak | tidak | `script:check:ui-size` | Memaksa komponen UI dipecah kecil, rapi, dapat dipakai ulang, serta cepat diaudit manusia & agen sebelum commit. |
| `vsa-boundary-linter`: Larang impor langsung lintas-slice di bawah src/features/ (VSA PH-0024) | pre-commit | tidak | tidak | `script:check:vsa` | Menjaga batas Vertical Slice Architecture deterministik dan cepat (<200ms) tanpa jaringan. |
| `diagrams-match-model`: Semua diagram SVG ter-render dan berkas dokumentasi turunan sesuai model | ci | tidak | tidak | `script:check:diagrams` | Deterministik tetapi butuh browser dan sekitar 20 detik, jadi terlalu berat untuk pre-commit. |
| `governance-unit-tests`: Uji unit hermetik seluruh guard | ci (bersyarat: guard scripts staged) | tidak | tidak | `script:check:governance:test` | Perlu dijalankan penuh di CI. Hook juga menjalankannya bila berkas skrip guard di-stage. |
| `slice-unit-tests`: Uji unit slice kode (bun test) | ci (bersyarat: src/ staged) | tidak | tidak | `script:test` | Sangat cepat (sekitar 0,1 detik), jadi hook menjalankannya bila src/ di-stage dan CI menjalankannya penuh. |
| `external-watch`: Kontrak API SP2KP publik dan daftar pantau regulasi BPK | scheduled | ya | ya | `script:watch:external` | Bergantung pada jaringan dan tanggal. Jaringan yang tidak stabil tidak boleh menggagalkan commit. |
| `upcoming-and-stale`: Tenggat mendekat dan bukti tidak resmi yang menua | scheduled | tidak | ya | `script:calendar:upcoming` | Hasilnya berubah menurut tanggal. Memblokir commit karena hari berganti adalah kesalahan desain. |
<!-- guards:end -->

## 3. Pola yang Dipakai

| Pola | Contoh | Kegunaan |
|---|---|---|
| **Bukti kutipan verbatim** | `evidence.snippet` pada kalender dan `het-hap-acuan.json` | Setiap klaim berpasal harus ada di teks arsip. Pernah menolak angka palsu (lihat §4). |
| **Angka turunan** | `fact-assertions.json` | Angka di dokumen dihitung ulang dari model CALM dan berkas, bukan diketik. |
| **Dokumen turunan yang diperiksa kesegarannya** | `kalender-tenggat.md`, tabel guard di dokumen ini | Satu sumber kebenaran (JSON), Markdown dibangkitkan, suntingan tangan terdeteksi. |
| **Waktu sebagai parameter** | `calendar_upcoming.py --today` | Logika inti murni, jam hanya masuk lewat argumen, jadi bisa diuji deterministik. |
| **Validasi mirror** | `skill-mirror-sync` | Dua salinan wajib identik, perbaikan satu perintah. |

## 4. Temuan Nyata yang Ditangkap Pola Ini

- **HET Minyakita Rp 15.700 dinisbatkan ke Permendag 18/2024.** Saat bukti diperiksa dari teks arsip, angkanya tidak ada: batang tubuh hanya menyatakan HET "ditetapkan oleh Menteri" (Pasal 10 ayat (2)). Dokumen dikoreksi dan angka itu kini berstatus `sumber-web-sekunder`.
- **Angka basi.** Dokumen menyebut `21` pemeran dan `61` diagram padahal model memuat `24` aktor dan `97` diagram. Guard `derived-facts` kini menghitung ulang, dan sempat menangkap kesalahan hitung saya sendiri (ikon statis ikut terhitung sebagai diagram).
- **Asumsi "regulasi belum ada di BPK".** Pengawas regulasi menemukan Perpres 29/2014 (SAKIP) ternyata ada, sehingga asumsi di daftar pantau salah.
- **Payload SP2KP publik membawa field identitas petugas** (`creator`, `created_by_user`, `verifikasi_*_by_user`). Pengawas kontrak melaporkannya setiap kali dijalankan agar ingesti selalu membuangnya.

## 5. Menambah Guard Baru

1. Tulis logika murni di `.agents/skills/repo-governance/scripts/lib/` dan uji hermetik di `test_*.py`.
2. Putuskan tier dengan tiga pertanyaan di §1. Bila ragu, mulai dari `ci` atau `scheduled`, jangan `pre-commit`.
3. Daftarkan di `guard-registry.json` lalu jalankan `bun run guards:docs`.
4. Untuk pre-commit, sambungkan sebagai bagian di `check_repo_drift.py` dan ukur waktunya.
5. Jalankan `bun run skills:sync` agar salinan `.claude` ikut.
