# Visualisasi Arsitektur To-Be Bertingkat (L1 Context → 4 Subsistem L2)

Dokumen ini menampilkan visualisasi bertingkat dari model **FINOS CALM v1.3 To-Be** ([`ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json)) dengan prinsip *Progressive Disclosure* untuk meminimalkan *cognitive debt* ([`08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md`](08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md), [`ADR-0001`](adr/ADR-0001-arsitektur-bertingkat-calm-l1-l2.md)).

Mulai dari **L1 (2 menit paham seluruh sistem)**, lalu *zoom-in* hanya ke subsistem L2 yang sedang dikerjakan.

---

## 1. Level 1 — Peta Konteks Besar ($\le 12$ Node)

Sumber CALM: [`architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json)

```mermaid
flowchart LR
    OPD["23 OPD Produsen Data<br/>Lokus BPKAD & DPMPTSP-UKM"]
    BPS["BPS Mempawah<br/>Pembina, Arsitek, Enklave"]
    WAL["Diskominfo Mempawah<br/>Prakom & Statistisi (Hub)"]
    BAP["Bapperida Mempawah<br/>RPJMD/RKPD & Forum SDI"]
    BUP["Bupati & Pimpinan Daerah<br/>Pengambil Kebijakan"]

    L21["L2-01 Sumber Data Terbuka<br/>WebAPI, CKAN, SIPD, DJPK, SP2KP"]
    L22["L2-02 Enklave Mikro BPS<br/>Zona 1 NDA: SE2026, DTSEN, Wilkerstat"]
    L23["L2-03 Hub Agent & Backend Rust<br/>Zona 2: sin-core, sin-cli, sin-server"]
    L24["L2-04 Delivery Hilir & EPSS<br/>Zona 3: Deck, Dosier 12j, TPID, EPSS"]

    OPD -->|"Data sektoral hulu"| L21
    L21 -->|"Snapshot terkurasi"| L23
    BPS -->|"Kueri terotorisasi"| L22
    L22 -->|"Agregat aman bebas BNBA"| L23
    BPS -->|"Operasi Hub"| L23
    WAL -->|"Co-driver Hub-and-Spoke"| L23
    L23 -->|"Keluaran lolos guardrails"| L24
    L24 --> BUP
    L24 --> BAP
    L24 -->|"Hasil siap pakai & bukti EPSS"| OPD
```

---

## 2. Zoom-In Level 2 — Subsistem L2-03 (*Hub* Coding Agent, Database Sentral SDMX+/GSBPM, & Cargo Workspace Rust 3-Crate)

Sumber CALM: [`l2-03-hub-agent-dan-backend.architecture.json`](../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json) | Keputusan: [`ADR-0002`](adr/ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md), [`ADR-0003`](adr/ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md), & [`ADR-0004`](adr/ADR-0004-database-sentral-sdmx-gsbpm-provenance-dan-worker.md)

```mermaid
flowchart TD
    BPS["Arsitek Sistem BPS"]
    PRK["Prakom & Statistisi Diskominfo"]
    SSOT["SSOT Repo & Arsip Bronze SHA-256<br/>roadmap.json + kalender + bukti mentah"]
    DB[("Database Sentral PostgreSQL 16 v2<br/>SDMX+ Bitemporal JSONB/GIN + RSE/CI<br/>Geo Temporal + Dokumen Full-Text + Graf Relasi")]

    CORE["crates/sin-core<br/>Pure Rust: Ingestor (calamine/csv/lopdf/reqwest)<br/>Agregator + Trace Provenance + Roadmap"]
    CLI["crates/sin-cli<br/>Agent-Ready CLI (clap: todo/ingest/query/trace/quality)"]
    SRV["crates/sin-server<br/>laravel/rust-framework (API + queue:work + schedule:work)"]
    AGT["Coding Agent Harness & Custom Skills<br/>AGY CLI / Codex / Claude"]
    BUN["Slice Generator Bun/TS<br/>insight-deck, dossier, tpid-brief"]
    GRD["Guardrails Deterministik<br/>CALM, Anti-Drift, RSE/CI, Anti-Leak"]

    SSOT --> CORE
    CORE <--> DB
    CORE --> CLI
    CORE -->|"API + Worker + Scheduler"| SRV
    BPS --> CLI
    PRK --> CLI
    AGT -->|"sin todo / ingest / query / trace --json"| CLI
    AGT --> BUN
    BUN --> GRD
```

---

## 3. Peta Lengkap Berkas CALM Bertingkat & Linimasa

| Tingkat | Berkas Model CALM v1.3 | Jumlah Node | Fokus |
|---|---|---:|---|
| **As-Is** | [`ssn-sdi-mempawah-as-is.architecture.json`](../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json) | 62 | Inventaris lengkap kondisi berjalan (`25` aktor, `36` sistem/aset, `1` ekosistem, `8` flow) |
| **To-Be L1** | [`ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json) | 10 | Peta konteks besar: 5 aktor inti + 4 subsistem `detailed-architecture` |
| **To-Be L2-01** | [`l2-01-sumber-data-nasional-daerah.architecture.json`](../../architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json) | 9 | Sumber terbuka nasional/daerah, adaptor *on-demand*, & snapshot |
| **To-Be L2-02** | [`l2-02-enklave-mikro-bps.architecture.json`](../../architecture/to-be/subsystems/l2-02-enklave-mikro-bps.architecture.json) | 7 | Zona 1 Enklave NDA BPS (`SE2026`, `DTSEN`, `Wilkerstat 2026_1`, SDC) |
| **To-Be L2-03** | [`l2-03-hub-agent-dan-backend.architecture.json`](../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json) | 10 | Zona 2 *Hub*: `sin-core`, `sin-cli`, `sin-server` (`laravel/rust-framework`), Coding Agent, Guardrails |
| **To-Be L2-04** | [`l2-04-delivery-hilir-epss.architecture.json`](../../architecture/to-be/subsystems/l2-04-delivery-hilir-epss.architecture.json) | 10 | Zona 3 *Spoke*: Deck 1-Klik, Dosier 12-Jam, Lembar TPID, Gerbang Rilis, Bukti EPSS 2026–2027 |
| **Timeline** | [`ssn-sdi-mempawah.timeline.json`](../../architecture/timelines/ssn-sdi-mempawah.timeline.json) | 2 momen | Evolusi `moment-2026-12-as-is` → `moment-2027-01-to-be-v1` tertaut ADR |
