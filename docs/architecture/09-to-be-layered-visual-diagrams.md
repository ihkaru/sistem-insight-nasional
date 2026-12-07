# Visualisasi Arsitektur To-Be Bertingkat (L1 Context → 4 Subsistem L2)

Dokumen ini menampilkan visualisasi bertingkat resmi dari model **FINOS CALM v1.3 To-Be** ([`ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json)) yang **dihasilkan otomatis** oleh `calm docify --export-diagrams svg` (`@finos/calm-cli`), sehingga selalu 100% identik (*zero drift*) dengan model JSON dan tampilan interaktif portal web `/arsitektur`. Prinsip kedalaman bertingkat (*Progressive Disclosure*) dijelaskan pada [`08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md`](08-pengelolaan-beban-kognitif-dan-kedalaman-arsitektur.md) dan [`ADR-0001`](adr/ADR-0001-arsitektur-bertingkat-calm-l1-l2.md).

---

## 1. Level 1 — Peta Konteks Besar ($\le 12$ Node)

- **Sumber SSoT JSON:** [`architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json)
- **Diagram Resmi CALM (`23` SVG):** ![To-Be L1 Context Diagram](to-be-generated/l1/docs/_diagrams/index-1.svg)

---

## 2. Zoom-In Level 2 — Subsistem L2-03 (*Hub* Coding Agent, Database Sentral SDMX+/GSBPM, Backend Rust, & Portal Inertia Svelte 5)

- **Sumber SSoT JSON:** [`l2-03-hub-agent-dan-backend.architecture.json`](../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json) | **ADR:** [`ADR-0002`](adr/ADR-0002-roadmap-terstruktur-json-dan-agent-ready-cli.md), [`ADR-0003`](adr/ADR-0003-rust-workspace-core-cli-dan-laravel-rust-server.md), [`ADR-0004`](adr/ADR-0004-database-sentral-sdmx-gsbpm-provenance-dan-worker.md)
- **Diagram Resmi Blok L2-03 (`27` SVG):** ![To-Be L2-03 Block Diagram](to-be-generated/l2-03/docs/_diagrams/index-1.svg)
- **Diagram Alur SSoT Web Delivery:** ![Alur SSoT Web Delivery](to-be-generated/l2-03/docs/flows/_diagrams/flow-l2-03-ssot-web-delivery-1.svg)

---

## 3. Peta Lengkap Berkas CALM Bertingkat, Linimasa, & Visualisasi SSoT

| Tingkat | Berkas Model CALM v1.3 | Node | Flow | SVG Resmi | Tautan Diagram Utama |
|---|---|---:|---:|---:|---|
| **As-Is** | [`ssn-sdi-mempawah-as-is.architecture.json`](../../architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json) | 62 | 8 | 136 | [`as-is index-1.svg`](as-is-generated/docs/_diagrams/index-1.svg) |
| **To-Be L1** | [`ssn-sdi-mempawah-to-be.architecture.json`](../../architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json) | 10 | 2 | 23 | [`to-be l1 index-1.svg`](to-be-generated/l1/docs/_diagrams/index-1.svg) |
| **To-Be L2-01** | [`l2-01-sumber-data-nasional-daerah.architecture.json`](../../architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json) | 10 | 0 | 20 | [`l2-01 index-1.svg`](to-be-generated/l2-01/docs/_diagrams/index-1.svg) |
| **To-Be L2-02** | [`l2-02-enklave-mikro-bps.architecture.json`](../../architecture/to-be/subsystems/l2-02-enklave-mikro-bps.architecture.json) | 7 | 0 | 14 | [`l2-02 index-1.svg`](to-be-generated/l2-02/docs/_diagrams/index-1.svg) |
| **To-Be L2-03** | [`l2-03-hub-agent-dan-backend.architecture.json`](../../architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json) | 12 | 2 | 27 | [`l2-03 index-1.svg`](to-be-generated/l2-03/docs/_diagrams/index-1.svg) |
| **To-Be L2-04** | [`l2-04-delivery-hilir-epss.architecture.json`](../../architecture/to-be/subsystems/l2-04-delivery-hilir-epss.architecture.json) | 11 | 1 | 18 | [`l2-04 index-1.svg`](to-be-generated/l2-04/docs/_diagrams/index-1.svg) |
| **Timeline** | [`ssn-sdi-mempawah.timeline.json`](../../architecture/timelines/ssn-sdi-mempawah.timeline.json) | 3 momen | — | — | Evolusi `as-is` → `foundation-live` → `to-be-v1` |
