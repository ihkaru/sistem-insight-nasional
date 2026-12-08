use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::Row;

use crate::error::{SinError, SinResult};
use crate::models::{
    ActorRecord, GovernanceTier, IngestionRunRecord, ObservationRecord, RawArtifactRecord,
};
use crate::store::CentralStore;

// ---------------------------------------------------------------------------
// Zero-dependency RFC 4648 Base64URL (no padding) for opaque keyset cursors
// ---------------------------------------------------------------------------

const B64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn b64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    let mut i = 0;
    while i + 3 <= input.len() {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8) | (input[i + 2] as u32);
        out.push(B64_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 6) & 63) as usize] as char);
        out.push(B64_ALPHABET[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = input.len() - i;
    if rem == 1 {
        let n = (input[i] as u32) << 16;
        out.push(B64_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8);
        out.push(B64_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 6) & 63) as usize] as char);
    }
    out
}

pub fn b64url_decode(encoded: &str) -> SinResult<Vec<u8>> {
    let trimmed = encoded.trim().trim_end_matches('=');
    if trimmed.is_empty() {
        return Err(SinError::Validation("cursor kosong".into()));
    }
    let mut vals = Vec::with_capacity(trimmed.len());
    for b in trimmed.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => {
                return Err(SinError::Validation(
                    "format cursor tidak valid (karakter base64url tidak dikenali)".into(),
                ));
            }
        };
        vals.push(v);
    }
    if vals.len() % 4 == 1 {
        return Err(SinError::Validation(
            "panjang cursor base64url tidak valid".into(),
        ));
    }
    let mut out = Vec::with_capacity((vals.len() * 3) / 4);
    let mut i = 0;
    while i + 4 <= vals.len() {
        let n = ((vals[i] as u32) << 18)
            | ((vals[i + 1] as u32) << 12)
            | ((vals[i + 2] as u32) << 6)
            | (vals[i + 3] as u32);
        out.push(((n >> 16) & 0xFF) as u8);
        out.push(((n >> 8) & 0xFF) as u8);
        out.push((n & 0xFF) as u8);
        i += 4;
    }
    let rem = vals.len() - i;
    if rem == 2 {
        let n = ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12);
        out.push(((n >> 16) & 0xFF) as u8);
    } else if rem == 3 {
        let n =
            ((vals[i] as u32) << 18) | ((vals[i + 1] as u32) << 12) | ((vals[i + 2] as u32) << 6);
        out.push(((n >> 16) & 0xFF) as u8);
        out.push(((n >> 8) & 0xFF) as u8);
    }
    Ok(out)
}

pub fn encode_cursor<T: Serialize>(cursor: &T) -> SinResult<String> {
    let bytes = serde_json::to_vec(cursor)?;
    Ok(b64url_encode(&bytes))
}

pub fn decode_cursor<T: for<'de> Deserialize<'de>>(raw: &str) -> SinResult<T> {
    let bytes = b64url_decode(raw)?;
    serde_json::from_slice(&bytes).map_err(|e| {
        SinError::Validation(format!(
            "cursor tidak valid atau rusak (gunakan nilai `next_cursor` persis dari respons sebelumnya): {e}"
        ))
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObsCursor {
    pub i: String,
    pub p: String,
    pub a: String,
    pub r: i32,
    pub o: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IdCursor {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CodelistCursor {
    pub l: String,
    pub c: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimeIdCursor {
    pub t: String,
    pub id: String,
}

// ---------------------------------------------------------------------------
// Universal Catalog & Reference DTOs (Indicators, Docs, Codelists, Activities, Actors, Runs, Artifacts)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct IndicatorListFilter {
    pub q: Option<String>,
    pub prefix: Option<String>,
    pub area: Option<String>,
    pub tier: Option<GovernanceTier>,
    pub collector: Option<String>,
    pub unit: Option<String>,
    #[serde(default)]
    pub include_stats: bool,
    pub limit: i64,
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IndicatorCatalogItem {
    pub indicator_id: String,
    pub name: String,
    pub sdsn_code: Option<String>,
    pub unit: String,
    pub higher_is_better: Option<bool>,
    pub metadata: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_rows: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub areas_count: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IndicatorListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub indicators: Vec<IndicatorCatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IndicatorDetailResponse {
    pub indicator_id: String,
    pub name: String,
    pub sdsn_code: Option<String>,
    pub unit: String,
    pub higher_is_better: Option<bool>,
    pub metadata: Value,
    pub current_rows: i64,
    pub total_rows_with_history: i64,
    pub min_period: Option<String>,
    pub max_period: Option<String>,
    pub areas_count: i64,
    pub areas_sample: Vec<String>,
    pub units_observed: Vec<String>,
    pub obs_statuses: Vec<String>,
    pub collectors: Vec<String>,
    pub dimension_keys: Vec<String>,
    pub attribute_keys: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_observations: Option<Vec<ObservationRecord>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct DocumentListFilter {
    pub q: Option<String>,
    pub doc_type: Option<String>,
    pub tier: Option<GovernanceTier>,
    pub area: Option<String>,
    pub collector: Option<String>,
    pub limit: i64,
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DocumentCatalogItem {
    pub doc_id: String,
    pub artifact_id: String,
    pub collector_entity_id: String,
    pub title: String,
    pub doc_type: String,
    pub tier: String,
    pub ref_area_code: Option<String>,
    pub published_date: Option<String>,
    pub classification: String,
    pub source_uri: String,
    pub sha256: String,
    pub chunks_total: i64,
    pub created_at: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DocumentListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub documents: Vec<DocumentCatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DocumentChunkItem {
    pub chunk_id: String,
    pub chunk_index: i32,
    pub page_number: Option<i32>,
    pub section_heading: Option<String>,
    pub content: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DocumentDetailResponse {
    pub document: DocumentCatalogItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chunks: Option<Vec<DocumentChunkItem>>,
    pub chunks_has_more: bool,
    pub chunks_next_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CodelistEntryItem {
    pub codelist_id: String,
    pub code: String,
    pub label: String,
    pub parent_code: Option<String>,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CodelistListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub entries: Vec<CodelistEntryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StatisticalActivityItem {
    pub activity_id: String,
    pub name: String,
    pub collector_entity_id: String,
    pub tier: String,
    pub romantik_code: Option<String>,
    pub arc_schedule: Option<String>,
    pub gsbpm_scope: String,
    pub created_at: String,
    pub artifacts_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ActivityListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub activities: Vec<StatisticalActivityItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ActorListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub actors: Vec<ActorRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IngestionRunListItem {
    pub run: IngestionRunRecord,
    pub activity_id: String,
    pub collector_entity_id: String,
    pub tier: String,
    pub source_format: String,
    pub source_uri: String,
    pub sha256: String,
    pub byte_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IngestionRunListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub runs: Vec<IngestionRunListItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ArtifactListResponse {
    pub count: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_page: Option<String>,
    pub artifacts: Vec<RawArtifactRecord>,
}

// ---------------------------------------------------------------------------
// CentralStore Universal Read & Discovery Implementations
// ---------------------------------------------------------------------------

fn opt_trim(s: Option<&str>) -> Option<String> {
    s.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(ToOwned::to_owned)
}

impl CentralStore {
    /// Discover any ingested indicator across PostgreSQL with keyset pagination and optional coverage stats.
    pub async fn list_indicators(
        &self,
        filter: &IndicatorListFilter,
    ) -> SinResult<IndicatorListResponse> {
        let eff_limit = if filter.limit <= 0 {
            50
        } else {
            filter.limit.clamp(1, 200)
        };
        let fetch_limit = eff_limit + 1;
        let cursor_id = match filter.cursor.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<IdCursor>(raw)?.id),
            None => None,
        };
        let q_like = opt_trim(filter.q.as_deref()).map(|s| format!("%{s}%"));
        let prefix_like = opt_trim(filter.prefix.as_deref()).map(|s| format!("{s}%"));
        let area = opt_trim(filter.area.as_deref());
        let tier_s = filter.tier.map(|t| t.as_str().to_string());
        let collector = opt_trim(filter.collector.as_deref());
        let unit = opt_trim(filter.unit.as_deref());

        let has_obs_filter = area.is_some() || tier_s.is_some() || collector.is_some();

        let rows = if filter.include_stats || has_obs_filter {
            sqlx::query(
                "SELECT i.indicator_id, i.name, i.sdsn_code, i.unit, i.higher_is_better, i.metadata,
                        COUNT(o.obs_id)::bigint AS current_rows,
                        MIN(o.time_period) AS min_period,
                        MAX(o.time_period) AS max_period,
                        COUNT(DISTINCT o.ref_area_code)::bigint AS areas_count
                 FROM indicators i
                 LEFT JOIN observations o
                   ON o.indicator_id = i.indicator_id
                  AND o.is_current = TRUE
                  AND ($4::text IS NULL OR o.ref_area_code = $4)
                  AND ($5::text IS NULL OR o.ref_area_tier = $5)
                  AND (
                      $6::text IS NULL OR EXISTS (
                          SELECT 1 FROM ingestion_runs r
                          JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
                          WHERE r.run_id = o.ingestion_run_id
                            AND a.collector_entity_id = $6
                      )
                  )
                 WHERE ($1::text IS NULL OR i.indicator_id > $1)
                   AND ($2::text IS NULL OR i.indicator_id ILIKE $2 OR i.name ILIKE $2)
                   AND ($3::text IS NULL OR i.indicator_id LIKE $3)
                   AND ($7::text IS NULL OR i.unit ILIKE $7)
                 GROUP BY i.indicator_id, i.name, i.sdsn_code, i.unit, i.higher_is_better, i.metadata
                 HAVING ($8::boolean = FALSE OR COUNT(o.obs_id) > 0)
                 ORDER BY i.indicator_id ASC
                 LIMIT $9",
            )
            .bind(&cursor_id)
            .bind(&q_like)
            .bind(&prefix_like)
            .bind(&area)
            .bind(&tier_s)
            .bind(&collector)
            .bind(&unit)
            .bind(has_obs_filter)
            .bind(fetch_limit)
            .fetch_all(self.pool())
            .await?
        } else {
            sqlx::query(
                "SELECT i.indicator_id, i.name, i.sdsn_code, i.unit, i.higher_is_better, i.metadata
                 FROM indicators i
                 WHERE ($1::text IS NULL OR i.indicator_id > $1)
                   AND ($2::text IS NULL OR i.indicator_id ILIKE $2 OR i.name ILIKE $2)
                   AND ($3::text IS NULL OR i.indicator_id LIKE $3)
                   AND ($4::text IS NULL OR i.unit ILIKE $4)
                 ORDER BY i.indicator_id ASC
                 LIMIT $5",
            )
            .bind(&cursor_id)
            .bind(&q_like)
            .bind(&prefix_like)
            .bind(&unit)
            .bind(fetch_limit)
            .fetch_all(self.pool())
            .await?
        };

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut indicators = Vec::with_capacity(slice.len());
        for r in slice {
            let (current_rows, min_period, max_period, areas_count) =
                if filter.include_stats || has_obs_filter {
                    (
                        Some(r.try_get::<i64, _>("current_rows")?),
                        r.try_get::<Option<String>, _>("min_period")?,
                        r.try_get::<Option<String>, _>("max_period")?,
                        Some(r.try_get::<i64, _>("areas_count")?),
                    )
                } else {
                    (None, None, None, None)
                };
            indicators.push(IndicatorCatalogItem {
                indicator_id: r.try_get("indicator_id")?,
                name: r.try_get("name")?,
                sdsn_code: r.try_get("sdsn_code")?,
                unit: r.try_get("unit")?,
                higher_is_better: r.try_get("higher_is_better")?,
                metadata: r.try_get("metadata")?,
                current_rows,
                min_period,
                max_period,
                areas_count,
            });
        }

        let next_cursor = if has_more {
            indicators
                .last()
                .map(|last| encode_cursor(&IdCursor { id: last.indicator_id.clone() }))
                .transpose()?
        } else {
            None
        };

        Ok(IndicatorListResponse {
            count: indicators.len(),
            has_more,
            next_cursor,
            next_page: None,
            indicators,
        })
    }

    /// Inspect full metadata, temporal/area coverage, JSONB dimension/attribute keys, and optional sample rows for one indicator.
    pub async fn get_indicator_detail(
        &self,
        indicator_id: &str,
        include_sample: bool,
    ) -> SinResult<IndicatorDetailResponse> {
        let ind_row = sqlx::query(
            "SELECT indicator_id, name, sdsn_code, unit, higher_is_better, metadata
             FROM indicators
             WHERE indicator_id = $1",
        )
        .bind(indicator_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or_else(|| {
            SinError::NotFound(format!("indikator `{indicator_id}` tidak ditemukan di PostgreSQL"))
        })?;

        let stats = sqlx::query(
            "SELECT
                COUNT(*) FILTER (WHERE is_current = TRUE)::bigint AS current_rows,
                COUNT(*)::bigint AS total_rows,
                MIN(time_period) FILTER (WHERE is_current = TRUE) AS min_period,
                MAX(time_period) FILTER (WHERE is_current = TRUE) AS max_period,
                COUNT(DISTINCT ref_area_code) FILTER (WHERE is_current = TRUE)::bigint AS areas_count
             FROM observations
             WHERE indicator_id = $1",
        )
        .bind(indicator_id)
        .fetch_one(self.pool())
        .await?;

        let areas_sample: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT ref_area_code
             FROM observations
             WHERE indicator_id = $1 AND is_current = TRUE
             ORDER BY ref_area_code ASC
             LIMIT 30",
        )
        .bind(indicator_id)
        .fetch_all(self.pool())
        .await?;

        let units_observed: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT unit
             FROM observations
             WHERE indicator_id = $1 AND is_current = TRUE
             ORDER BY unit ASC
             LIMIT 20",
        )
        .bind(indicator_id)
        .fetch_all(self.pool())
        .await?;

        let obs_statuses: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT obs_status
             FROM observations
             WHERE indicator_id = $1 AND is_current = TRUE
             ORDER BY obs_status ASC
             LIMIT 20",
        )
        .bind(indicator_id)
        .fetch_all(self.pool())
        .await?;

        let collectors: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT a.collector_entity_id
             FROM observations o
             JOIN ingestion_runs r ON r.run_id = o.ingestion_run_id
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             WHERE o.indicator_id = $1 AND o.is_current = TRUE
             ORDER BY a.collector_entity_id ASC
             LIMIT 20",
        )
        .bind(indicator_id)
        .fetch_all(self.pool())
        .await?;

        let dimension_keys: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT k
             FROM (
                SELECT dimensions FROM observations
                WHERE indicator_id = $1 AND is_current = TRUE
                LIMIT 200
             ) sub,
             LATERAL jsonb_object_keys(sub.dimensions) AS k
             ORDER BY k ASC
             LIMIT 50",
        )
        .bind(indicator_id)
        .fetch_all(self.pool())
        .await?;

        let attribute_keys: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT k
             FROM (
                SELECT attributes FROM observations
                WHERE indicator_id = $1 AND is_current = TRUE
                LIMIT 200
             ) sub,
             LATERAL jsonb_object_keys(sub.attributes) AS k
             ORDER BY k ASC
             LIMIT 50",
        )
        .bind(indicator_id)
        .fetch_all(self.pool())
        .await?;

        let sample_observations = if include_sample {
            let res = self
                .query_observations(&crate::models::QueryFilter {
                    indicator_id: Some(indicator_id.to_string()),
                    limit: 10,
                    with_context: false,
                    with_quality: false,
                    ..Default::default()
                })
                .await?;
            Some(res.observations)
        } else {
            None
        };

        Ok(IndicatorDetailResponse {
            indicator_id: ind_row.try_get("indicator_id")?,
            name: ind_row.try_get("name")?,
            sdsn_code: ind_row.try_get("sdsn_code")?,
            unit: ind_row.try_get("unit")?,
            higher_is_better: ind_row.try_get("higher_is_better")?,
            metadata: ind_row.try_get("metadata")?,
            current_rows: stats.try_get("current_rows")?,
            total_rows_with_history: stats.try_get("total_rows")?,
            min_period: stats.try_get("min_period")?,
            max_period: stats.try_get("max_period")?,
            areas_count: stats.try_get("areas_count")?,
            areas_sample,
            units_observed,
            obs_statuses,
            collectors,
            dimension_keys,
            attribute_keys,
            sample_observations,
        })
    }

    /// List ingested regulations, publications, dossiers, and transcripts (`knowledge_documents`) with cursor pagination.
    pub async fn list_documents(
        &self,
        filter: &DocumentListFilter,
    ) -> SinResult<DocumentListResponse> {
        let eff_limit = if filter.limit <= 0 {
            50
        } else {
            filter.limit.clamp(1, 200)
        };
        let fetch_limit = eff_limit + 1;
        let cursor = match filter.cursor.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<TimeIdCursor>(raw)?),
            None => None,
        };
        let c_t = cursor.as_ref().map(|c| c.t.clone());
        let c_id = cursor.as_ref().map(|c| c.id.clone());
        let q_like = opt_trim(filter.q.as_deref()).map(|s| format!("%{s}%"));
        let doc_type = opt_trim(filter.doc_type.as_deref());
        let tier_s = filter.tier.map(|t| t.as_str().to_string());
        let area = opt_trim(filter.area.as_deref());
        let collector = opt_trim(filter.collector.as_deref());

        let rows = sqlx::query(
            "SELECT d.doc_id, d.artifact_id, d.collector_entity_id, d.title, d.doc_type,
                    d.tier, d.ref_area_code, d.published_date, d.classification, d.source_uri,
                    d.sha256, d.created_at, d.metadata,
                    COUNT(c.chunk_id)::bigint AS chunks_total
             FROM knowledge_documents d
             LEFT JOIN document_chunks c ON c.doc_id = d.doc_id
             WHERE ($1::text IS NULL OR d.created_at < $1 OR (d.created_at = $1 AND d.doc_id > $2))
               AND ($3::text IS NULL OR d.title ILIKE $3 OR d.source_uri ILIKE $3)
               AND ($4::text IS NULL OR d.doc_type = $4)
               AND ($5::text IS NULL OR d.tier = $5)
               AND ($6::text IS NULL OR d.ref_area_code = $6)
               AND ($7::text IS NULL OR d.collector_entity_id = $7)
             GROUP BY d.doc_id, d.artifact_id, d.collector_entity_id, d.title, d.doc_type,
                      d.tier, d.ref_area_code, d.published_date, d.classification, d.source_uri,
                      d.sha256, d.created_at, d.metadata
             ORDER BY d.created_at DESC, d.doc_id ASC
             LIMIT $8",
        )
        .bind(&c_t)
        .bind(&c_id)
        .bind(&q_like)
        .bind(&doc_type)
        .bind(&tier_s)
        .bind(&area)
        .bind(&collector)
        .bind(fetch_limit)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut documents = Vec::with_capacity(slice.len());
        for r in slice {
            documents.push(DocumentCatalogItem {
                doc_id: r.try_get("doc_id")?,
                artifact_id: r.try_get("artifact_id")?,
                collector_entity_id: r.try_get("collector_entity_id")?,
                title: r.try_get("title")?,
                doc_type: r.try_get("doc_type")?,
                tier: r.try_get("tier")?,
                ref_area_code: r.try_get("ref_area_code")?,
                published_date: r.try_get("published_date")?,
                classification: r.try_get("classification")?,
                source_uri: r.try_get("source_uri")?,
                sha256: r.try_get("sha256")?,
                chunks_total: r.try_get("chunks_total")?,
                created_at: r.try_get("created_at")?,
                metadata: r.try_get("metadata")?,
            });
        }

        let next_cursor = if has_more {
            documents
                .last()
                .map(|last| {
                    encode_cursor(&TimeIdCursor {
                        t: last.created_at.clone(),
                        id: last.doc_id.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };

        Ok(DocumentListResponse {
            count: documents.len(),
            has_more,
            next_cursor,
            next_page: None,
            documents,
        })
    }

    /// Read a specific ingested knowledge document, with optional paginated `chunks` (`?include=chunks`).
    pub async fn get_document_detail(
        &self,
        doc_id: &str,
        include_chunks: bool,
        chunk_limit: i64,
        chunk_cursor: Option<&str>,
    ) -> SinResult<DocumentDetailResponse> {
        let r = sqlx::query(
            "SELECT d.doc_id, d.artifact_id, d.collector_entity_id, d.title, d.doc_type,
                    d.tier, d.ref_area_code, d.published_date, d.classification, d.source_uri,
                    d.sha256, d.created_at, d.metadata,
                    (SELECT COUNT(*)::bigint FROM document_chunks c WHERE c.doc_id = d.doc_id) AS chunks_total
             FROM knowledge_documents d
             WHERE d.doc_id = $1",
        )
        .bind(doc_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or_else(|| SinError::NotFound(format!("dokumen `{doc_id}` tidak ditemukan")))?;

        let document = DocumentCatalogItem {
            doc_id: r.try_get("doc_id")?,
            artifact_id: r.try_get("artifact_id")?,
            collector_entity_id: r.try_get("collector_entity_id")?,
            title: r.try_get("title")?,
            doc_type: r.try_get("doc_type")?,
            tier: r.try_get("tier")?,
            ref_area_code: r.try_get("ref_area_code")?,
            published_date: r.try_get("published_date")?,
            classification: r.try_get("classification")?,
            source_uri: r.try_get("source_uri")?,
            sha256: r.try_get("sha256")?,
            chunks_total: r.try_get("chunks_total")?,
            created_at: r.try_get("created_at")?,
            metadata: r.try_get("metadata")?,
        };

        if !include_chunks {
            return Ok(DocumentDetailResponse {
                document,
                chunks: None,
                chunks_has_more: false,
                chunks_next_cursor: None,
            });
        }

        let eff_limit = if chunk_limit <= 0 {
            50
        } else {
            chunk_limit.clamp(1, 200)
        };
        let after_idx: Option<i32> = match chunk_cursor.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => {
                let id_c = decode_cursor::<IdCursor>(raw)?;
                Some(id_c.id.parse::<i32>().map_err(|_| {
                    SinError::Validation("chunk_cursor harus berisi indeks chunk numerik".into())
                })?)
            }
            None => None,
        };

        let rows = sqlx::query(
            "SELECT chunk_id, chunk_index, page_number, section_heading, content, metadata
             FROM document_chunks
             WHERE doc_id = $1
               AND ($2::int4 IS NULL OR chunk_index > $2)
             ORDER BY chunk_index ASC
             LIMIT $3",
        )
        .bind(doc_id)
        .bind(after_idx)
        .bind(eff_limit + 1)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut chunks = Vec::with_capacity(slice.len());
        for row in slice {
            chunks.push(DocumentChunkItem {
                chunk_id: row.try_get("chunk_id")?,
                chunk_index: row.try_get("chunk_index")?,
                page_number: row.try_get("page_number")?,
                section_heading: row.try_get("section_heading")?,
                content: row.try_get("content")?,
                metadata: row.try_get("metadata")?,
            });
        }

        let chunks_next_cursor = if has_more {
            chunks
                .last()
                .map(|c| {
                    encode_cursor(&IdCursor {
                        id: c.chunk_index.to_string(),
                    })
                })
                .transpose()?
        } else {
            None
        };

        Ok(DocumentDetailResponse {
            document,
            chunks: Some(chunks),
            chunks_has_more: has_more,
            chunks_next_cursor,
        })
    }

    /// List official reference codelist entries (`codelists`) with keyset pagination.
    pub async fn list_codelists(
        &self,
        codelist_id: Option<&str>,
        q: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<CodelistListResponse> {
        let eff_limit = if limit <= 0 { 100 } else { limit.clamp(1, 500) };
        let cur = match cursor.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<CodelistCursor>(raw)?),
            None => None,
        };
        let c_l = cur.as_ref().map(|c| c.l.clone());
        let c_c = cur.as_ref().map(|c| c.c.clone());
        let cid = opt_trim(codelist_id);
        let q_like = opt_trim(q).map(|s| format!("%{s}%"));

        let rows = sqlx::query(
            "SELECT codelist_id, code, label, parent_code, valid_from, valid_to, metadata
             FROM codelists
             WHERE ($1::text IS NULL OR (codelist_id, code) > ($1, $2))
               AND ($3::text IS NULL OR codelist_id = $3)
               AND ($4::text IS NULL OR code ILIKE $4 OR label ILIKE $4 OR codelist_id ILIKE $4)
             ORDER BY codelist_id ASC, code ASC
             LIMIT $5",
        )
        .bind(&c_l)
        .bind(&c_c)
        .bind(&cid)
        .bind(&q_like)
        .bind(eff_limit + 1)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut entries = Vec::with_capacity(slice.len());
        for r in slice {
            entries.push(CodelistEntryItem {
                codelist_id: r.try_get("codelist_id")?,
                code: r.try_get("code")?,
                label: r.try_get("label")?,
                parent_code: r.try_get("parent_code")?,
                valid_from: r.try_get("valid_from")?,
                valid_to: r.try_get("valid_to")?,
                metadata: r.try_get("metadata")?,
            });
        }
        let next_cursor = if has_more {
            entries
                .last()
                .map(|e| {
                    encode_cursor(&CodelistCursor {
                        l: e.codelist_id.clone(),
                        c: e.code.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };

        Ok(CodelistListResponse {
            count: entries.len(),
            has_more,
            next_cursor,
            next_page: None,
            entries,
        })
    }

    /// List registered statistical activities (`statistical_activities`) with keyset pagination.
    pub async fn list_activities(
        &self,
        tier: Option<GovernanceTier>,
        collector: Option<&str>,
        q: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<ActivityListResponse> {
        let eff_limit = if limit <= 0 { 100 } else { limit.clamp(1, 200) };
        let cursor_id = match cursor.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<IdCursor>(raw)?.id),
            None => None,
        };
        let tier_s = tier.map(|t| t.as_str().to_string());
        let coll = opt_trim(collector);
        let q_like = opt_trim(q).map(|s| format!("%{s}%"));

        let rows = sqlx::query(
            "SELECT a.activity_id, a.name, a.collector_entity_id, a.tier, a.romantik_code,
                    a.arc_schedule, a.gsbpm_scope, a.created_at,
                    COUNT(ra.artifact_id)::bigint AS artifacts_count
             FROM statistical_activities a
             LEFT JOIN raw_artifacts ra ON ra.activity_id = a.activity_id
             WHERE ($1::text IS NULL OR a.activity_id > $1)
               AND ($2::text IS NULL OR a.tier = $2)
               AND ($3::text IS NULL OR a.collector_entity_id = $3)
               AND ($4::text IS NULL OR a.activity_id ILIKE $4 OR a.name ILIKE $4)
             GROUP BY a.activity_id, a.name, a.collector_entity_id, a.tier, a.romantik_code,
                      a.arc_schedule, a.gsbpm_scope, a.created_at
             ORDER BY a.activity_id ASC
             LIMIT $5",
        )
        .bind(&cursor_id)
        .bind(&tier_s)
        .bind(&coll)
        .bind(&q_like)
        .bind(eff_limit + 1)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut activities = Vec::with_capacity(slice.len());
        for r in slice {
            activities.push(StatisticalActivityItem {
                activity_id: r.try_get("activity_id")?,
                name: r.try_get("name")?,
                collector_entity_id: r.try_get("collector_entity_id")?,
                tier: r.try_get("tier")?,
                romantik_code: r.try_get("romantik_code")?,
                arc_schedule: r.try_get("arc_schedule")?,
                gsbpm_scope: r.try_get("gsbpm_scope")?,
                created_at: r.try_get("created_at")?,
                artifacts_count: r.try_get("artifacts_count")?,
            });
        }
        let next_cursor = if has_more {
            activities
                .last()
                .map(|a| encode_cursor(&IdCursor { id: a.activity_id.clone() }))
                .transpose()?
        } else {
            None
        };

        Ok(ActivityListResponse {
            count: activities.len(),
            has_more,
            next_cursor,
            next_page: None,
            activities,
        })
    }

    /// List institutional actors (`actors`) with keyset pagination.
    pub async fn list_actors(
        &self,
        tier: Option<GovernanceTier>,
        role: Option<&str>,
        q: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<ActorListResponse> {
        let eff_limit = if limit <= 0 { 100 } else { limit.clamp(1, 200) };
        let cursor_id = match cursor.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<IdCursor>(raw)?.id),
            None => None,
        };
        let tier_s = tier.map(|t| t.as_str().to_string());
        let role_f = opt_trim(role);
        let q_like = opt_trim(q).map(|s| format!("%{s}%"));

        let rows = sqlx::query(
            "SELECT entity_id, display_name, tier, role
             FROM actors
             WHERE ($1::text IS NULL OR entity_id > $1)
               AND ($2::text IS NULL OR tier = $2)
               AND ($3::text IS NULL OR role ILIKE $3)
               AND ($4::text IS NULL OR entity_id ILIKE $4 OR display_name ILIKE $4)
             ORDER BY entity_id ASC
             LIMIT $5",
        )
        .bind(&cursor_id)
        .bind(&tier_s)
        .bind(&role_f)
        .bind(&q_like)
        .bind(eff_limit + 1)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut actors = Vec::with_capacity(slice.len());
        for r in slice {
            actors.push(ActorRecord {
                entity_id: r.try_get("entity_id")?,
                display_name: r.try_get("display_name")?,
                tier: r.try_get("tier")?,
                role: r.try_get("role")?,
            });
        }
        let next_cursor = if has_more {
            actors
                .last()
                .map(|a| encode_cursor(&IdCursor { id: a.entity_id.clone() }))
                .transpose()?
        } else {
            None
        };

        Ok(ActorListResponse {
            count: actors.len(),
            has_more,
            next_cursor,
            next_page: None,
            actors,
        })
    }

    /// List ingestion runs (`ingestion_runs` joined with `raw_artifacts`) newest-first via keyset cursor.
    pub async fn list_runs(
        &self,
        status: Option<&str>,
        collector: Option<&str>,
        activity_id: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<IngestionRunListResponse> {
        let eff_limit = if limit <= 0 { 50 } else { limit.clamp(1, 200) };
        let cur = match cursor.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<TimeIdCursor>(raw)?),
            None => None,
        };
        let c_t = cur.as_ref().map(|c| c.t.clone());
        let c_id = cur.as_ref().map(|c| c.id.clone());
        let st_f = opt_trim(status);
        let coll = opt_trim(collector);
        let act = opt_trim(activity_id);

        let rows = sqlx::query(
            "SELECT r.run_id, r.artifact_id, r.executor_mode, r.ingestor_name, r.skill_version,
                    r.git_commit, r.started_at, r.finished_at, r.status, r.rows_ingested, r.rows_rejected,
                    a.activity_id, a.collector_entity_id, a.tier, a.source_format, a.source_uri, a.sha256, a.byte_size
             FROM ingestion_runs r
             JOIN raw_artifacts a ON a.artifact_id = r.artifact_id
             WHERE ($1::text IS NULL OR r.started_at < $1 OR (r.started_at = $1 AND r.run_id > $2))
               AND ($3::text IS NULL OR r.status = $3)
               AND ($4::text IS NULL OR a.collector_entity_id = $4)
               AND ($5::text IS NULL OR a.activity_id = $5)
             ORDER BY r.started_at DESC, r.run_id ASC
             LIMIT $6",
        )
        .bind(&c_t)
        .bind(&c_id)
        .bind(&st_f)
        .bind(&coll)
        .bind(&act)
        .bind(eff_limit + 1)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut runs = Vec::with_capacity(slice.len());
        for r in slice {
            runs.push(IngestionRunListItem {
                run: IngestionRunRecord {
                    run_id: r.try_get("run_id")?,
                    artifact_id: r.try_get("artifact_id")?,
                    executor_mode: r.try_get("executor_mode")?,
                    ingestor_name: r.try_get("ingestor_name")?,
                    skill_version: r.try_get("skill_version")?,
                    git_commit: r.try_get("git_commit")?,
                    started_at: r.try_get("started_at")?,
                    finished_at: r.try_get("finished_at")?,
                    status: r.try_get("status")?,
                    rows_ingested: r.try_get("rows_ingested")?,
                    rows_rejected: r.try_get("rows_rejected")?,
                },
                activity_id: r.try_get("activity_id")?,
                collector_entity_id: r.try_get("collector_entity_id")?,
                tier: r.try_get("tier")?,
                source_format: r.try_get("source_format")?,
                source_uri: r.try_get("source_uri")?,
                sha256: r.try_get("sha256")?,
                byte_size: r.try_get("byte_size")?,
            });
        }
        let next_cursor = if has_more {
            runs.last()
                .map(|x| {
                    encode_cursor(&TimeIdCursor {
                        t: x.run.started_at.clone(),
                        id: x.run.run_id.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };

        Ok(IngestionRunListResponse {
            count: runs.len(),
            has_more,
            next_cursor,
            next_page: None,
            runs,
        })
    }

    /// List immutable Bronze artifacts (`raw_artifacts`) newest-first with keyset cursor.
    pub async fn list_artifacts(
        &self,
        activity_id: Option<&str>,
        collector: Option<&str>,
        source_format: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<ArtifactListResponse> {
        let eff_limit = if limit <= 0 { 50 } else { limit.clamp(1, 200) };
        let cur = match cursor.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Some(decode_cursor::<TimeIdCursor>(raw)?),
            None => None,
        };
        let c_t = cur.as_ref().map(|c| c.t.clone());
        let c_id = cur.as_ref().map(|c| c.id.clone());
        let act = opt_trim(activity_id);
        let coll = opt_trim(collector);
        let fmt = opt_trim(source_format);

        let rows = sqlx::query(
            "SELECT artifact_id, activity_id, collector_entity_id, tier, source_format,
                    source_uri, sha256, byte_size, collected_at, fetched_at, classification, metadata
             FROM raw_artifacts
             WHERE ($1::text IS NULL OR fetched_at < $1 OR (fetched_at = $1 AND artifact_id > $2))
               AND ($3::text IS NULL OR activity_id = $3)
               AND ($4::text IS NULL OR collector_entity_id = $4)
               AND ($5::text IS NULL OR source_format = $5)
             ORDER BY fetched_at DESC, artifact_id ASC
             LIMIT $6",
        )
        .bind(&c_t)
        .bind(&c_id)
        .bind(&act)
        .bind(&coll)
        .bind(&fmt)
        .bind(eff_limit + 1)
        .fetch_all(self.pool())
        .await?;

        let has_more = rows.len() as i64 > eff_limit;
        let slice = if has_more {
            &rows[..eff_limit as usize]
        } else {
            &rows[..]
        };

        let mut artifacts = Vec::with_capacity(slice.len());
        for r in slice {
            artifacts.push(RawArtifactRecord {
                artifact_id: r.try_get("artifact_id")?,
                activity_id: r.try_get("activity_id")?,
                collector_entity_id: r.try_get("collector_entity_id")?,
                tier: r.try_get("tier")?,
                source_format: r.try_get("source_format")?,
                source_uri: r.try_get("source_uri")?,
                sha256: r.try_get("sha256")?,
                byte_size: r.try_get("byte_size")?,
                collected_at: r.try_get("collected_at")?,
                fetched_at: r.try_get("fetched_at")?,
                classification: r.try_get("classification")?,
                metadata_json: r.try_get("metadata")?,
            });
        }
        let next_cursor = if has_more {
            artifacts
                .last()
                .map(|a| {
                    encode_cursor(&TimeIdCursor {
                        t: a.fetched_at.clone(),
                        id: a.artifact_id.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };

        Ok(ArtifactListResponse {
            count: artifacts.len(),
            has_more,
            next_cursor,
            next_page: None,
            artifacts,
        })
    }

    /// Retrieve one Bronze artifact by ID.
    pub async fn get_artifact_detail(&self, artifact_id: &str) -> SinResult<RawArtifactRecord> {
        let r = sqlx::query(
            "SELECT artifact_id, activity_id, collector_entity_id, tier, source_format,
                    source_uri, sha256, byte_size, collected_at, fetched_at, classification, metadata
             FROM raw_artifacts
             WHERE artifact_id = $1",
        )
        .bind(artifact_id)
        .fetch_optional(self.pool())
        .await?
        .ok_or_else(|| SinError::NotFound(format!("artefak `{artifact_id}` tidak ditemukan")))?;

        Ok(RawArtifactRecord {
            artifact_id: r.try_get("artifact_id")?,
            activity_id: r.try_get("activity_id")?,
            collector_entity_id: r.try_get("collector_entity_id")?,
            tier: r.try_get("tier")?,
            source_format: r.try_get("source_format")?,
            source_uri: r.try_get("source_uri")?,
            sha256: r.try_get("sha256")?,
            byte_size: r.try_get("byte_size")?,
            collected_at: r.try_get("collected_at")?,
            fetched_at: r.try_get("fetched_at")?,
            classification: r.try_get("classification")?,
            metadata_json: r.try_get("metadata")?,
        })
    }

    /// Format a canonical CSV representation of observations (RFC 4180 escaped) for CLI & export pipelines.
    pub fn format_observations_csv(observations: &[ObservationRecord]) -> SinResult<String> {
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            "obs_id",
            "indicator_id",
            "indicator_name",
            "ref_area_code",
            "ref_area_tier",
            "time_period",
            "obs_value",
            "obs_value_text",
            "unit",
            "obs_status",
            "revision_no",
            "is_current",
            "collector_entity_id",
            "source_format",
            "source_uri",
            "dimensions_json",
            "attributes_json",
        ])
        .map_err(|e| SinError::Parse {
            format: "csv".into(),
            message: e.to_string(),
        })?;
        for o in observations {
            wtr.write_record([
                o.obs_id.as_str(),
                o.indicator_id.as_str(),
                o.indicator_name.as_str(),
                o.ref_area_code.as_str(),
                o.ref_area_tier.as_str(),
                o.time_period.as_str(),
                &o.obs_value.map(|v| v.to_string()).unwrap_or_default(),
                o.obs_value_text.as_deref().unwrap_or(""),
                o.unit.as_str(),
                o.obs_status.as_str(),
                &o.revision_no.to_string(),
                if o.is_current { "true" } else { "false" },
                o.collector_entity_id.as_str(),
                o.source_format.as_str(),
                o.source_uri.as_str(),
                &serde_json::to_string(&o.dimensions).unwrap_or_else(|_| json!({}).to_string()),
                &serde_json::to_string(&o.attributes).unwrap_or_else(|_| json!({}).to_string()),
            ])
            .map_err(|e| SinError::Parse {
                format: "csv".into(),
                message: e.to_string(),
            })?;
        }
        let bytes = wtr.into_inner().map_err(|e| SinError::Parse {
            format: "csv".into(),
            message: e.to_string(),
        })?;
        String::from_utf8(bytes).map_err(|e| SinError::Parse {
            format: "csv".into(),
            message: e.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_and_obs_cursor_roundtrip_cleanly() {
        let cur = ObsCursor {
            i: "sp2kp.beras_medium".into(),
            p: "2026-12-07".into(),
            a: "6104".into(),
            r: 2,
            o: "obs-12345".into(),
        };
        let tok = encode_cursor(&cur).expect("encode");
        assert!(!tok.contains('+'));
        assert!(!tok.contains('/'));
        assert!(!tok.contains('='));
        let decoded: ObsCursor = decode_cursor(&tok).expect("decode");
        assert_eq!(decoded, cur);
    }

    #[test]
    fn rejects_malformed_cursor_with_validation_error() {
        let err = decode_cursor::<ObsCursor>("!!!not-valid-base64!!!").unwrap_err();
        assert!(matches!(err, SinError::Validation(_)));
        let err2 = decode_cursor::<ObsCursor>("e30").unwrap_err();
        assert!(matches!(err2, SinError::Validation(_)));
    }

    #[test]
    fn formats_observations_as_rfc4180_csv() {
        let obs = ObservationRecord {
            obs_id: "obs-1".into(),
            series_key: "sk-1".into(),
            ingestion_run_id: "run-1".into(),
            indicator_id: "sp2kp.beras_medium".into(),
            indicator_name: "Beras Medium, Pasar \"Sebukit Rama\"".into(),
            ref_area_code: "6104".into(),
            ref_area_tier: "kabkot".into(),
            time_period: "2026-12-07".into(),
            obs_value: Some(14500.0),
            obs_value_text: None,
            unit: "Rp/Kg".into(),
            obs_status: "final".into(),
            rse_pct: None,
            ci_lower: None,
            ci_upper: None,
            sample_n: None,
            reliability_grade: None,
            revision_no: 1,
            is_current: true,
            superseded_by: None,
            valid_from: "2026-12-07T11:00:00Z".into(),
            valid_to: None,
            dimensions: json!({"pasar": "Sebukit Rama"}),
            attributes: json!({"sumber": "SP2KP"}),
            collector_entity_id: "kab-6102-disperindagnaker".into(),
            source_format: "api_json".into(),
            source_uri: "https://api-sp2kp.kemendag.go.id".into(),
            artifact_sha256: "a".repeat(64),
        };
        let csv = CentralStore::format_observations_csv(&[obs]).expect("csv");
        assert!(csv.starts_with("obs_id,indicator_id,indicator_name,"));
        assert!(csv.contains("\"Beras Medium, Pasar \"\"Sebukit Rama\"\"\""));
        assert!(csv.contains("14500"));
    }
}
