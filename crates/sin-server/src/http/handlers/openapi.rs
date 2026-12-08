use std::sync::OnceLock;

use laravel::prelude::*;
use serde_json::Value;

const OPENAPI_RAW_JSON: &str = r#"{
  "openapi": "3.1.0",
  "info": {
    "title": "Sistem Insight Nasional (SIN) API",
    "version": "1.1.0",
    "description": "Universal PostgreSQL-First SDMX+ data, provenance, documents, and governance HTTP/JSON API. Supports opaque base64url keyset cursor pagination (cursor, next_cursor, next_page, has_more), tiered rate limits (X-RateLimit-*, Retry-After), optional Idempotency-Key on writes, per-key killswitch, and Bearer / X-API-Key authentication."
  },
  "servers": [
    { "url": "/api/v1", "description": "API v1 relative base" }
  ],
  "components": {
    "securitySchemes": {
      "bearerAuth": { "type": "http", "scheme": "bearer" },
      "apiKeyHeader": { "type": "apiKey", "in": "header", "name": "X-API-Key" }
    }
  },
  "paths": {
    "/health": { "get": { "summary": "Liveness, engine capabilities, and auth status" } },
    "/openapi.json": { "get": { "summary": "Machine-readable OpenAPI 3.1.0 specification" } },
    "/taxonomy": { "get": { "summary": "Canonical portal taxonomies and governance roles" } },
    "/architecture": { "get": { "summary": "FINOS CALM architecture models and metadata" } },
    "/growth-quality": { "get": { "summary": "Live PostgreSQL Growth Quality report (Indonesia & Mempawah)" } },
    "/welfare": { "get": { "summary": "Live PostgreSQL 5+1 Welfare Dashboard with SP2KP daily, DTSEN Desil 1 (67 villages + 14 Kalbar kab/kota), & external cost-of-living/BMKG 9-kecamatan pressure overlays" } },
    "/geo/mempawah/desa": { "get": { "summary": "Simplified Wilkerstat 2026_1 GeoJSON for all 67 Mempawah villages joined with KK & business muatan (cached 24h)" } },
    "/geo/mempawah/kec": { "get": { "summary": "Simplified Wilkerstat 2026_1 GeoJSON for all 9 Mempawah sub-districts (cached 24h)" } },
    "/geo/mempawah/sls": { "get": { "summary": "O(1) on-demand Wilkerstat 2026_1 Sub-SLS/RT polygons for one village (?iddesa=10digit, cached 24h)" } },
    "/policy-brief": { "get": { "summary": "Decision-first policy brief and 9-slide deck JSON" } },
    "/indicators": {
      "get": {
        "summary": "Discover all ingested indicators with keyset pagination",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [
          { "name": "q", "in": "query", "schema": { "type": "string" } },
          { "name": "prefix", "in": "query", "schema": { "type": "string" } },
          { "name": "area", "in": "query", "schema": { "type": "string" } },
          { "name": "tier", "in": "query", "schema": { "type": "string" } },
          { "name": "collector", "in": "query", "schema": { "type": "string" } },
          { "name": "unit", "in": "query", "schema": { "type": "string" } },
          { "name": "include", "in": "query", "schema": { "type": "string", "enum": ["stats"] } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 50, "maximum": 200 } },
          { "name": "cursor", "in": "query", "schema": { "type": "string" } }
        ]
      }
    },
    "/indicators/{indicator_id}": {
      "get": {
        "summary": "Indicator schema, temporal/area coverage, JSONB dimension/attribute keys, and optional sample rows",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [
          { "name": "indicator_id", "in": "path", "required": true, "schema": { "type": "string" } },
          { "name": "include", "in": "query", "schema": { "type": "string", "enum": ["sample"] } }
        ]
      }
    },
    "/observations": {
      "get": {
        "summary": "Universal SDMX+ observations query with bitemporal AS-OF, JSONB filters, period ranges, and keyset cursor pagination",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }],
        "parameters": [
          { "name": "indicator", "in": "query", "schema": { "type": "string" } },
          { "name": "prefix", "in": "query", "schema": { "type": "string" } },
          { "name": "q", "in": "query", "schema": { "type": "string" } },
          { "name": "area", "in": "query", "schema": { "type": "string" } },
          { "name": "tier", "in": "query", "schema": { "type": "string" } },
          { "name": "period", "in": "query", "schema": { "type": "string" } },
          { "name": "period_from", "in": "query", "schema": { "type": "string" } },
          { "name": "period_to", "in": "query", "schema": { "type": "string" } },
          { "name": "collector", "in": "query", "schema": { "type": "string" } },
          { "name": "activity", "in": "query", "schema": { "type": "string" } },
          { "name": "run_id", "in": "query", "schema": { "type": "string" } },
          { "name": "status", "in": "query", "schema": { "type": "string" } },
          { "name": "dim_json", "in": "query", "schema": { "type": "string" } },
          { "name": "attr_json", "in": "query", "schema": { "type": "string" } },
          { "name": "facet_json", "in": "query", "schema": { "type": "string" } },
          { "name": "as_of", "in": "query", "schema": { "type": "string", "format": "date-time" } },
          { "name": "include_history", "in": "query", "schema": { "type": "boolean", "default": false } },
          { "name": "exclude_flagged", "in": "query", "schema": { "type": "boolean", "default": false } },
          { "name": "flag", "in": "query", "schema": { "type": "string" } },
          { "name": "with_context", "in": "query", "schema": { "type": "boolean", "default": true } },
          { "name": "with_quality", "in": "query", "schema": { "type": "boolean", "default": true } },
          { "name": "limit", "in": "query", "schema": { "type": "integer", "default": 100, "maximum": 500 } },
          { "name": "cursor", "in": "query", "schema": { "type": "string" } }
        ]
      }
    },
    "/trace/{obs_id}": {
      "get": {
        "summary": "W3C PROV-O full lineage trace for one observation",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/documents": {
      "get": {
        "summary": "List ingested regulations, publications, and transcripts with cursor pagination",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/documents/{doc_id}": {
      "get": {
        "summary": "Document metadata and optional paginated full-text chunks (?include=chunks)",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/search": {
      "get": {
        "summary": "Full-text PostgreSQL tsvector GIN search across documents and contexts",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/codelists": {
      "get": {
        "summary": "List official KBKI/COICOP/Wilkerstat/EPSS reference codelists",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/activities": {
      "get": {
        "summary": "List registered statistical activities and artifact counts",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/actors": {
      "get": {
        "summary": "List institutional data producers/collectors across 6 governance tiers",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/geo": {
      "get": {
        "summary": "List temporal Wilkerstat/Kemendagri geographic units",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/runs": {
      "get": {
        "summary": "List ingestion runs newest-first with Bronze artifact metadata",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/artifacts": {
      "get": {
        "summary": "List immutable Bronze raw artifacts newest-first",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/artifacts/{artifact_id}": {
      "get": {
        "summary": "Inspect a single immutable Bronze artifact record",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/graph": {
      "get": {
        "summary": "Traverse entity knowledge graph links",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/graph/links": {
      "post": {
        "summary": "Create or upsert an entity graph link (supports Idempotency-Key)",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/ingest/dispatch": {
      "post": {
        "summary": "Dispatch or run any ingestion/sync job (supports Idempotency-Key; kinds: snapshot, docs, dssd, bps_sync, bps_national_sync, djpk_sync, ckan_sync, ckan_kalbar_sync, sp2kp_sync, fx_monetary_sync, commodity_sync, climate_sync, world_bank_asean_sync, dtsen_sync, external_all_sync, release_watch, youtube_transcript, file, api)",
        "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }]
      }
    },
    "/sources/freshness": { "get": { "summary": "Watermark freshness & lifecycle class report", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } },
    "/sources/completeness": { "get": { "summary": "All-years source completeness audit", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } },
    "/quality": { "get": { "summary": "GSBPM/EPSS validation quality report", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } },
    "/anomalies": { "get": { "summary": "Forensic anomaly triage report", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } },
    "/db/health": { "get": { "summary": "PostgreSQL 16 v2 health report", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } },
    "/db/sanity": { "get": { "summary": "16-point NO-DUMMY, privacy, and provenance sanity report", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } },
    "/db/tables": { "get": { "summary": "PostgreSQL table row counts and sample previews", "security": [{ "bearerAuth": [] }, { "apiKeyHeader": [] }] } }
  }
}"#;

/// GET /api/v1/openapi.json — Public machine-readable OpenAPI 3.1.0 contract for all SIN endpoints.
pub async fn openapi_spec() -> Json<Value> {
    static CACHED: OnceLock<Value> = OnceLock::new();
    let spec = CACHED.get_or_init(|| {
        serde_json::from_str(OPENAPI_RAW_JSON).expect("OPENAPI_RAW_JSON must be valid JSON")
    });
    Json(spec.clone())
}
