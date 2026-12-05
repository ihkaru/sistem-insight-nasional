---
name: sin-cli
description: Use when querying structured roadmap todos (human_only/agent_only/hybrid), ingesting multi-format data sources (PDF/Excel/CSV/API/Snapshot), querying SDMX+ observations paired with expert context, tracing W3C PROV-O provenance back to data collectors, or auditing GSBPM/EPSS data quality via the `sin` Rust CLI.
---

# `sin` Agent-Ready CLI Guide

`sin` adalah CLI murni Rust (`crates/sin-cli`) di atas `crates/sin-core` yang dirancang mengikuti standar *Agent-Ready CLI* (`--json`, `--fields`, `--schema`, `--dry-run`, *semantic exit codes*, dan `next_actions`).

## Perintah Utama (Selalu Gunakan `--json` saat Dipanggil Agen)

1. **Pilah To-Do Roadmap (Manusia vs Agen vs Hybrid):**
   ```bash
   cargo run -q -p sin-cli -- todo --executor human --ready --json
   cargo run -q -p sin-cli -- todo --executor agent --ready --fields id,title,priority_tier,next_actions --json
   cargo run -q -p sin-cli -- todo --executor hybrid --ready --json
   ```
2. **Muat Data & Uji dengan `--dry-run` Lebih Dulu:**
   ```bash
   cargo run -q -p sin-cli -- ingest snapshot --dry-run --json
   cargo run -q -p sin-cli -- ingest snapshot --json
   cargo run -q -p sin-cli -- ingest file <path> --activity <id> --collector <entity_id> --tier opd --dry-run --json
   ```
3. **Query Berpasangan Konteks Pakar & Mutu:**
   ```bash
   cargo run -q -p sin-cli -- query --indicator bps.tpt --area 6104 --json
   ```
4. **Telusur Sumber Sampai Pengumpul Data (*Provenance Trace*):**
   ```bash
   cargo run -q -p sin-cli -- trace <obs_id> --json
   ```
5. **Pantau Kualitas Validasi GSBPM & EPSS:**
   ```bash
   cargo run -q -p sin-cli -- quality --json
   ```
6. **Introspeksi JSON Schema Offline:**
   ```bash
   cargo run -q -p sin-cli -- schema todo
   ```

## Semantic Exit Codes
- `0`: Sukses
- `2`: Error validasi argumen atau format berkas
- `3`: Diblokir guardrail privasi/kebijakan (mis. PII/BNBA atau token rahasia terdeteksi)
- `4`: Resource tidak ditemukan / drift
- `5`: Error database, I/O, atau HTTP eksternal
