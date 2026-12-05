# ADR-0001: Arsitektur Bertingkat FINOS CALM L1 → L2 (`detailed-architecture`)

- **Tanggal:** `2026-12-05`
- **Status:** Diterima
- **Terkait:** [`08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md`](../08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md), `EA-08`, `RISK-03`, `RISK-18`

## Konteks
Model As-Is [`ssn-sdi-mempawah-as-is.architecture.json`](../../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json) menampung 25 aktor dan 36 sistem/aset dalam satu berkas JSON tunggal. Meskipun berguna sebagai inventaris lengkap, menaruh seluruh arsitektur To-Be dalam satu berkas monolitik akan menaikkan *cognitive debt* manusia sekaligus memboroskan *context window* Coding Agent.

## Keputusan
Arsitektur **To-Be** dipecah menjadi dua kedalaman resmi FINOS CALM v1.3 yang terhubung melalui properti `details["detailed-architecture"]` dan dipetakan secara lokal offline pada [`architecture/url-mapping.json`](../../../architecture/url-mapping.json):
1. **Level 1 (Konteks / Peta Besar, $\le 12$ node):** [`architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json`](../../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json) — hanya memuat aktor utama dan 4 batas subsistem besar.
2. **Level 2 (4 Subsistem *Zoom-In*, masing-masing $\le 12$ node):**
   - `l2-01-sumber-data-nasional-daerah.architecture.json` (WebAPI BPS, CKAN, SIPD, SP2KP, DJPK)
   - `l2-02-enklave-mikro-bps.architecture.json` (Zona 1 NDA/UU PDP: Wilkerstat `2026_1`, `SE2026`, `DTSEN`, SDC)
   - `l2-03-hub-agent-dan-backend.architecture.json` (Zona 2 *Hub*: `sin-core`, `sin-cli`, `sin-server` `laravel/rust-framework`, guardrails)
   - `l2-04-delivery-hilir-epss.architecture.json` (Zona 3 *Spoke*: Deck 1-Klik, Dosier 12-Jam, Lembar TPID, Gerbang Rilis, Bukti EPSS 2026–2027)
3. **Evolusi Temporal:** Transisi As-Is → To-Be dimodelkan lewat [`architecture/timelines/ssn-sdi-mempawah.timeline.json`](../../../architecture/timelines/ssn-sdi-mempawah.timeline.json) yang menautkan ADR ini.

## Alternatif yang Ditolak
- **Satu berkas JSON To-Be monolitik:** ditolak karena melampaui kapasitas kognitif manusia saat review dan memperbesar risiko *cognitive surrender*.
- **Diagram Mermaid manual terpisah tanpa model CALM:** ditolak karena mudah menyimpang (*drift*) dan tidak dapat divalidasi oleh `calm validate --strict`.

## Konsekuensi
- **Positif:** Gambaran besar To-Be dapat dipahami dalam $\le 2$ menit; setiap subsistem dapat divalidasi dan dikembangkan secara terisolasi.
- **Risiko/Beban:** `package.json` dan CI harus memvalidasi seluruh berkas L1 + L2 + timeline (`bun run calm:validate:all`), dan setiap berkas baru harus didaftarkan di `architecture/url-mapping.json`.
