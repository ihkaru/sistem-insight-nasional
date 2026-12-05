# Skema Database Sentral PostgreSQL 16 (SDMX+ / GSBPM / W3C PROV-O)

Seluruh skema berada di **Zona 2 (Data Terbuka & Agregat Aman — Nol BNBA/PII)** dan dibuat otomatis secara idempoten oleh `CentralStore::connect` di `crates/sin-core/src/store.rs`.

## 5 Kelompok Tabel (11 Tabel Inti)

1. **Pemeran & Kegiatan Statistik (W3C PROV-O `Agent` & `Activity`):**
   - `actors (entity_id, display_name, tier, role, updated_at)` — diisi otomatis dari `docs/references/00-index/actor-registry.json` agar tahan perubahan nomenklatur dinas/wilayah (`EA-06`).
   - `statistical_activities (activity_id, name, collector_entity_id, tier, romantik_code, arc_schedule, gsbpm_scope, created_at)` — mengikat kegiatan ke kode ROMANTIK dan jadwal rilis (ARC).
   - `raw_artifacts (artifact_id, activity_id, collector_entity_id, tier, source_format, source_uri, sha256, byte_size, collected_at, fetched_at, classification, metadata JSONB)` — bukti *Bronze* tak berubah.

2. **Kamus & Standar Data (SDMX / SDSN):**
   - `indicators (indicator_id, name, sdsn_code, unit, higher_is_better BOOLEAN)`
   - `codelists (codelist_id, code, label, parent_code, valid_from, valid_to)`

3. **Observasi Multi-Dimensi Fleksibel (SDMX+ `JSONB` + GIN Index):**
   - `observations (obs_id, ingestion_run_id, indicator_id, indicator_name, ref_area_code, ref_area_tier, time_period, obs_value, obs_value_text, unit, dimensions JSONB, attributes JSONB, created_at)`
   - Indeks utama:
     - `idx_obs_ind_area_time (indicator_id, ref_area_code, time_period)`
     - `idx_obs_dimensions_gin USING gin (dimensions jsonb_path_ops)` — memungkinkan penyaringan dimensi apa pun (`dimensions @> '{"komoditas":"Padi"}'::jsonb`) tanpa migrasi skema!
     - `idx_obs_attributes_gin USING gin (attributes jsonb_path_ops)`

4. **Konteks Proses Bisnis GSBPM, Validasi EPSS, & Pakar Lapangan:**
   - `ingestion_runs (run_id, artifact_id, executor_mode, ingestor_name, skill_version, git_commit, started_at, finished_at, status, rows_ingested, rows_rejected)`
   - `validation_checks (check_id, run_id, gsbpm_phase, epss_indicator_code, rule_name, passed BOOLEAN, rows_checked, rows_failed, error_rate, detail JSONB, checked_at)`
   - `expert_contexts (context_id, indicator_id, ref_area_code, time_period, evidence_label, author_role, summary, source_ref, created_at)`

5. **Sitasi Keluaran & Umpan Balik Pengguna:**
   - `insight_citations (citation_id, publication_id, publication_type, obs_id, context_id, created_at)`
   - `deck_reactions (reaction_id, role, forum, makes_sense, useful, requested_addition, created_at)`

## Rantai Pelacakan Penuh (`sin trace <obs_id>`)
```text
observations (obs_id)
  ──► ingestion_runs (run_id, ingestor_name, skill_version, git_commit)
        ├──► validation_checks (gsbpm_phase, epss_indicator_code, passed, error_rate)
        └──► raw_artifacts (sha256, source_format, source_uri, classification)
               ├──► statistical_activities (activity_name, romantik_code, arc_schedule)
               └──► actors (collector_entity_id, display_name, tier)
```
