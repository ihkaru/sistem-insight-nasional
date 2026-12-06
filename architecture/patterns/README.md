# Katalog Pola Arsitektur Perusahaan (*FINOS CALM Patterns*, `PH-0021`)

Keempat pola baku di folder ini mengikat seluruh arsitektur `architecture/to-be/` dan implementasi `crates/` serta `src/features/`:

1. **PAT-01 (`context-paired-ingestion.pattern.json`)** — Setiap data masuk wajib membawa provenans epistemik (`EA-04`), faset SDMX 3.0 (`attributes.facets`), dan melewati *shift-left* `ingest_guard`.
2. **PAT-02 (`privacy-uupdp-disclosure-control.pattern.json`)** — Pemisahan keras Zona 1 (Enklave Mikro BPS) vs Zona 2 (Hub Analitik) dengan blokir BNBA/PII (`EA-02`) dan supresi sel kecil $k \ge 5$.
3. **PAT-03 (`cross-level-entity-registry.pattern.json`)** — Ketahanan nomenklatur wilayah & kelembagaan lewat `entity_id` kanonis dan *crosswalk* 10-digit BPS–Kemendagri.
4. **PAT-04 (`human-in-the-loop-signoff.pattern.json`)** — Pemisahan peran `[AGENT]` (menyiapkan data, guardrails, draf deskriptif T1) vs `[HUMAN]` (validasi pakar, pengesahan kebijakan pada forum wajib `EA-09`).
