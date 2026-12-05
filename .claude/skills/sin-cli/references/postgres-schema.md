# Skema Database Sentral Unified Multi-Model PostgreSQL 16 v2 (15 Tabel)

Seluruh skema berada di **Zona 2 (Data Terbuka & Agregat Aman — Nol BNBA/PII)**, terikat `FOREIGN KEY` ketat, dan dibuat/di-upgrade otomatis secara idempoten oleh `CentralStore::connect` di `crates/sin-core/src/store.rs`.

## 5 Kelompok Tabel (15 Tabel Inti)

1. **Pemeran, Wilayah Temporal, & Arsip *Bronze* Idempoten:**
   - `actors (entity_id PK, display_name, tier, role, updated_at)` — diisi otomatis dari `actor-registry.json`.
   - `geo_units (geo_id PK, kemendagri_code, bps_code, name, tier, parent_geo_id FK, valid_from, valid_to, replaced_by, aliases JSONB, metadata JSONB)` — crosswalk 10-digit & hierarki wilayah tahan pemekaran (`1` prov, `1` kab, `9` kec, `67` desa dari Wilkerstat `2026_1`; siap *opt-in* PostGIS).
   - `statistical_activities (activity_id PK, ..., collector_entity_id FK -> actors)`
   - `raw_artifacts (artifact_id PK, activity_id FK, collector_entity_id FK, ..., sha256, metadata JSONB, UNIQUE(activity_id, sha256))` — bukti *Bronze* idempoten.

2. **Kamus & Standar Data (SDMX / SDSN):**
   - `indicators (indicator_id PK, name, sdsn_code, unit, higher_is_better BOOLEAN)`
   - `codelists (codelist_id, code, label, parent_code, valid_from, valid_to)`

3. **Observasi SDMX+ *Bitemporal*, *Idempotent*, & Ketidakpastian Survei (`observations`):**
   - Kolom inti + `series_key` (SHA-256 kanonis dari indicator + area + period + sorted dimensions) dengan partial unique index `uq_obs_current_series ON (series_key) WHERE is_current = TRUE`.
   - **Ketidakpastian Survei Kelas Satu:** `obs_status` (`provisional|final|audited|revised`), `rse_pct`, `ci_lower`, `ci_upper`, `sample_n`, `reliability_grade` (`A|B|C|NA`).
   - **Bitemporal Versioning:** `revision_no`, `is_current BOOLEAN`, `superseded_by`, `valid_from TIMESTAMPTZ`, `valid_to TIMESTAMPTZ` (mendukung kueri `--as-of` & `--include-history`).
   - **Dimensi Fleksibel:** `dimensions JSONB` & `attributes JSONB` berindeks GIN (`jsonb_path_ops`).

4. **Proses Bisnis GSBPM, Konteks Pakar, & Gudang Dokumen Full-Text:**
   - `ingestion_runs`, `validation_checks` (fase GSBPM & kode EPSS), `expert_contexts`.
   - `knowledge_documents (doc_id PK, artifact_id FK, collector_entity_id FK, title, doc_type, tier, ...)` — menyimpan PDF Perda/SK/SOP/dosier.
   - `document_chunks (chunk_id PK, doc_id FK, chunk_index, page_number, section_heading, content, content_tsv TSVECTOR GENERATED ALWAYS ... STORED)` + GIN index `idx_doc_chunks_tsv_gin` untuk `sin search` (siap *opt-in* `pgvector`).

5. **Graf Relasi Lintas Entitas (*Knowledge Graph* Ringan) & Umpan Balik:**
   - `entity_links (link_id PK, source_type, source_id, relation_type, target_type, target_id, weight, valid_from, valid_to, evidence_label, source_ref, metadata JSONB)` — menautkan `subkegiatan APBD` ↔ `program OPD` ↔ `indikator RPJMD` ↔ `wilayah desa` ↔ `indikator EPSS`.
   - `insight_citations` & `deck_reactions`.
