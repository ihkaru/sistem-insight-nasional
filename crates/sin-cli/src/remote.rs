use reqwest::{Client, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sin_core::{
    ActivityListResponse, ActorListResponse, AnomalyTriageReport, ArtifactListResponse,
    CalendarQuery, CalendarReport, CodelistListResponse, DbHealthReport, DbSanityReport,
    DbTablesPreviewReport, DiversityFocus, DiversityReport, DoctorFixReport, DoctorReport,
    DocumentDetailResponse, DocumentListFilter, DocumentListResponse, EntityLinkInput,
    EntityLinkRecord, GeoUnitRecord, GovernanceTier, GraphQueryResult, IndicatorDetailResponse,
    IndicatorListFilter, IndicatorListResponse, IngestionRunListResponse, InsightFeedbackFilter,
    InsightFeedbackInput, InsightFeedbackListResponse, InsightFeedbackRecord,
    InsightFeedbackResolveInput, ProvenanceTrace, QualityReport, QueryFilter, QueryResult,
    RawArtifactRecord, SearchResult, SinError, SinResult, SourcesCheckReport,
    SourcesCompletenessReport, SourcesFreshnessReport, TimelineQuery, TimelineReport, TodoQuery,
    TodoReport,
};

/// Lightweight HTTP+JSON client allowing `sin` CLI to operate seamlessly against a remote `sin-server`
/// (e.g. Coolify on ThinkStation) using `base_url` + `Authorization: Bearer <api_key>`, without exposing PostgreSQL.
pub struct RemoteClient {
    base_url: String,
    api_key: Option<String>,
    http: Client,
}

impl RemoteClient {
    pub fn new(base_url: &str, api_key: Option<&str>) -> SinResult<Self> {
        let http = Client::builder()
            .user_agent("sin-cli/1.1")
            .timeout(std::time::Duration::from_secs(180))
            .build()
            .map_err(|e| SinError::Http(format!("gagal inisialisasi HTTP client: {e}")))?;
        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: api_key
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned),
            http,
        })
    }

    fn with_auth(&self, req: RequestBuilder) -> RequestBuilder {
        let req = req.header("accept", "application/json");
        match &self.api_key {
            Some(key) => req.bearer_auth(key),
            None => req,
        }
    }

    async fn send_json<T: DeserializeOwned>(&self, req: RequestBuilder) -> SinResult<T> {
        let resp = self
            .with_auth(req)
            .send()
            .await
            .map_err(|e| SinError::Http(format!("gagal menghubungi `{}`: {e}", self.base_url)))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| SinError::Http(format!("gagal membaca respons server: {e}")))?;

        if status.is_success() {
            return serde_json::from_str(&text).map_err(|e| {
                SinError::Http(format!("respons JSON dari server tidak sesuai skema: {e}"))
            });
        }

        let server_msg = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v.get("message").and_then(Value::as_str).map(ToOwned::to_owned))
            .unwrap_or_else(|| text.chars().take(240).collect());

        match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(SinError::PolicyBlocked(
                format!("HTTP {}: {server_msg}", status.as_u16()),
            )),
            StatusCode::NOT_FOUND => Err(SinError::NotFound(server_msg)),
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
                Err(SinError::Validation(server_msg))
            }
            _ => Err(SinError::Http(format!(
                "HTTP {} dari `{}`: {server_msg}",
                status.as_u16(),
                self.base_url
            ))),
        }
    }

    pub async fn health(&self) -> SinResult<Value> {
        let url = format!("{}/api/v1/health", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn todos(&self, query: &TodoQuery) -> SinResult<TodoReport> {
        let url = format!("{}/api/v1/todos", self.base_url);
        let executor = match query.executor {
            sin_core::ExecutorFilter::All => "all",
            sin_core::ExecutorFilter::HumanOnly => "human",
            sin_core::ExecutorFilter::AgentOnly => "agent",
            sin_core::ExecutorFilter::Hybrid => "hybrid",
        };
        let mut params: Vec<(&str, String)> = vec![
            ("executor", executor.to_string()),
            ("ready", query.ready_only.to_string()),
            ("include_done", query.include_done.to_string()),
            ("include_deferred", query.include_deferred.to_string()),
        ];
        if let Some(w) = &query.wave {
            params.push(("wave", w.clone()));
        }
        if let Some(t) = &query.priority_tier {
            params.push(("priority_tier", t.clone()));
        }
        if let Some(r) = &query.role {
            params.push(("role", r.clone()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn calendar(&self, query: &CalendarQuery) -> SinResult<CalendarReport> {
        let url = format!("{}/api/v1/calendar", self.base_url);
        let mut params: Vec<(&str, String)> = vec![(
            "needs_confirmation",
            query.needs_confirmation_only.to_string(),
        )];
        if let Some(r) = &query.role {
            params.push(("role", r.clone()));
        }
        if let Some(c) = &query.category {
            params.push(("category", c.clone()));
        }
        if let Some(v) = &query.verification {
            params.push(("verification", v.clone()));
        }
        if let Some(w) = &query.window {
            params.push(("window", w.clone()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn timeline(&self, query: &TimelineQuery) -> SinResult<TimelineReport> {
        let url = format!("{}/api/v1/timeline", self.base_url);
        let mut params: Vec<(&str, String)> = vec![
            ("include_done", query.include_done.to_string()),
            (
                "needs_confirmation",
                query.needs_confirmation_only.to_string(),
            ),
        ];
        if let Some(r) = &query.role {
            params.push(("role", r.clone()));
        }
        if let Some(s) = &query.source {
            params.push(("source", s.clone()));
        }
        if let Some(l) = &query.label {
            params.push(("label", l.clone()));
        }
        if let Some(a) = &query.as_of {
            params.push(("as_of", a.clone()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn query_observations(&self, filter: &QueryFilter) -> SinResult<QueryResult> {
        let url = format!("{}/api/v1/observations", self.base_url);
        let mut params: Vec<(&str, String)> = vec![
            ("limit", filter.limit.to_string()),
            ("with_context", filter.with_context.to_string()),
            ("with_quality", filter.with_quality.to_string()),
        ];
        if let Some(v) = &filter.indicator_id {
            params.push(("indicator", v.clone()));
        }
        if let Some(v) = &filter.indicator_prefix {
            params.push(("prefix", v.clone()));
        }
        if let Some(v) = &filter.search_q {
            params.push(("q", v.clone()));
        }
        if let Some(v) = &filter.ref_area_code {
            params.push(("area", v.clone()));
        }
        if let Some(v) = filter.ref_area_tier {
            params.push(("tier", v.as_str().to_string()));
        }
        if let Some(v) = &filter.time_period {
            params.push(("period", v.clone()));
        }
        if let Some(v) = &filter.period_from {
            params.push(("period_from", v.clone()));
        }
        if let Some(v) = &filter.period_to {
            params.push(("period_to", v.clone()));
        }
        if let Some(v) = &filter.collector_entity_id {
            params.push(("collector", v.clone()));
        }
        if let Some(v) = &filter.activity_id {
            params.push(("activity", v.clone()));
        }
        if let Some(v) = &filter.run_id {
            params.push(("run_id", v.clone()));
        }
        if let Some(v) = &filter.obs_status {
            params.push(("status", v.clone()));
        }
        if let Some(v) = &filter.dimension_filter {
            params.push(("dim_json", serde_json::to_string(v)?));
        }
        if let Some(v) = &filter.attribute_filter {
            params.push(("attr_json", serde_json::to_string(v)?));
        }
        if let Some(v) = &filter.facet_filter {
            params.push(("facet_json", serde_json::to_string(v)?));
        }
        if let Some(v) = &filter.as_of {
            params.push(("as_of", v.clone()));
        }
        if filter.include_history {
            params.push(("include_history", "true".to_string()));
        }
        if filter.exclude_flagged {
            params.push(("exclude_flagged", "true".to_string()));
        }
        if let Some(v) = &filter.quality_flag {
            params.push(("flag", v.clone()));
        }
        if let Some(v) = &filter.cursor {
            params.push(("cursor", v.clone()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_indicators(
        &self,
        filter: &IndicatorListFilter,
    ) -> SinResult<IndicatorListResponse> {
        let url = format!("{}/api/v1/indicators", self.base_url);
        let mut params: Vec<(&str, String)> = vec![("limit", filter.limit.to_string())];
        if let Some(v) = &filter.q {
            params.push(("q", v.clone()));
        }
        if let Some(v) = &filter.prefix {
            params.push(("prefix", v.clone()));
        }
        if let Some(v) = &filter.area {
            params.push(("area", v.clone()));
        }
        if let Some(t) = filter.tier {
            params.push(("tier", t.as_str().to_string()));
        }
        if let Some(v) = &filter.collector {
            params.push(("collector", v.clone()));
        }
        if let Some(v) = &filter.unit {
            params.push(("unit", v.clone()));
        }
        if filter.include_stats {
            params.push(("include", "stats".to_string()));
        }
        if let Some(v) = &filter.cursor {
            params.push(("cursor", v.clone()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn show_indicator(
        &self,
        indicator_id: &str,
        include_sample: bool,
    ) -> SinResult<IndicatorDetailResponse> {
        let url = format!("{}/api/v1/indicators/{indicator_id}", self.base_url);
        let mut req = self.http.get(&url);
        if include_sample {
            req = req.query(&[("include", "sample")]);
        }
        self.send_json(req).await
    }

    pub async fn list_documents(
        &self,
        filter: &DocumentListFilter,
    ) -> SinResult<DocumentListResponse> {
        let url = format!("{}/api/v1/documents", self.base_url);
        let mut params: Vec<(&str, String)> = vec![("limit", filter.limit.to_string())];
        if let Some(v) = &filter.q {
            params.push(("q", v.clone()));
        }
        if let Some(v) = &filter.doc_type {
            params.push(("doc_type", v.clone()));
        }
        if let Some(t) = filter.tier {
            params.push(("tier", t.as_str().to_string()));
        }
        if let Some(v) = &filter.area {
            params.push(("area", v.clone()));
        }
        if let Some(v) = &filter.collector {
            params.push(("collector", v.clone()));
        }
        if let Some(v) = &filter.cursor {
            params.push(("cursor", v.clone()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn show_document(
        &self,
        doc_id: &str,
        include_chunks: bool,
        chunk_limit: i64,
        chunk_cursor: Option<&str>,
    ) -> SinResult<DocumentDetailResponse> {
        let url = format!("{}/api/v1/documents/{doc_id}", self.base_url);
        let mut params: Vec<(&str, String)> = vec![("chunk_limit", chunk_limit.to_string())];
        if include_chunks {
            params.push(("include", "chunks".to_string()));
        }
        if let Some(c) = chunk_cursor {
            params.push(("chunk_cursor", c.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_codelists(
        &self,
        codelist: Option<&str>,
        q: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<CodelistListResponse> {
        let url = format!("{}/api/v1/codelists", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(v) = codelist {
            params.push(("codelist", v.to_string()));
        }
        if let Some(v) = q {
            params.push(("q", v.to_string()));
        }
        if let Some(v) = cursor {
            params.push(("cursor", v.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_activities(
        &self,
        tier: Option<GovernanceTier>,
        collector: Option<&str>,
        q: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<ActivityListResponse> {
        let url = format!("{}/api/v1/activities", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(t) = tier {
            params.push(("tier", t.as_str().to_string()));
        }
        if let Some(v) = collector {
            params.push(("collector", v.to_string()));
        }
        if let Some(v) = q {
            params.push(("q", v.to_string()));
        }
        if let Some(v) = cursor {
            params.push(("cursor", v.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_actors(
        &self,
        tier: Option<GovernanceTier>,
        role: Option<&str>,
        q: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<ActorListResponse> {
        let url = format!("{}/api/v1/actors", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(t) = tier {
            params.push(("tier", t.as_str().to_string()));
        }
        if let Some(v) = role {
            params.push(("role", v.to_string()));
        }
        if let Some(v) = q {
            params.push(("q", v.to_string()));
        }
        if let Some(v) = cursor {
            params.push(("cursor", v.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_runs(
        &self,
        status: Option<&str>,
        collector: Option<&str>,
        activity: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<IngestionRunListResponse> {
        let url = format!("{}/api/v1/runs", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(v) = status {
            params.push(("status", v.to_string()));
        }
        if let Some(v) = collector {
            params.push(("collector", v.to_string()));
        }
        if let Some(v) = activity {
            params.push(("activity", v.to_string()));
        }
        if let Some(v) = cursor {
            params.push(("cursor", v.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_artifacts(
        &self,
        activity: Option<&str>,
        collector: Option<&str>,
        format: Option<&str>,
        limit: i64,
        cursor: Option<&str>,
    ) -> SinResult<ArtifactListResponse> {
        let url = format!("{}/api/v1/artifacts", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(v) = activity {
            params.push(("activity", v.to_string()));
        }
        if let Some(v) = collector {
            params.push(("collector", v.to_string()));
        }
        if let Some(v) = format {
            params.push(("format", v.to_string()));
        }
        if let Some(v) = cursor {
            params.push(("cursor", v.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn show_artifact(&self, artifact_id: &str) -> SinResult<RawArtifactRecord> {
        let url = format!("{}/api/v1/artifacts/{artifact_id}", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn trace_observation(&self, obs_id: &str) -> SinResult<ProvenanceTrace> {
        let url = format!("{}/api/v1/trace/{obs_id}", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn quality_report(
        &self,
        collector: Option<&str>,
        epss: Option<&str>,
    ) -> SinResult<QualityReport> {
        let url = format!("{}/api/v1/quality", self.base_url);
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(c) = collector {
            params.push(("collector", c.to_string()));
        }
        if let Some(e) = epss {
            params.push(("epss", e.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn dispatch_ingest(&self, payload: &Value) -> SinResult<Value> {
        let url = format!("{}/api/v1/ingest/dispatch", self.base_url);
        self.send_json(self.http.post(&url).json(payload)).await
    }

    pub async fn search_knowledge(
        &self,
        query: &str,
        tier: Option<GovernanceTier>,
        limit: i64,
    ) -> SinResult<SearchResult> {
        let url = format!("{}/api/v1/search", self.base_url);
        let mut params = vec![("q", query.to_string()), ("limit", limit.to_string())];
        if let Some(t) = tier {
            params.push(("tier", t.as_str().to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn query_graph(
        &self,
        node: Option<&str>,
        relation: Option<&str>,
        limit: i64,
    ) -> SinResult<GraphQueryResult> {
        let url = format!("{}/api/v1/graph", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(n) = node {
            params.push(("node", n.to_string()));
        }
        if let Some(r) = relation {
            params.push(("relation", r.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn create_graph_link(&self, input: &EntityLinkInput) -> SinResult<EntityLinkRecord> {
        let url = format!("{}/api/v1/graph/links", self.base_url);
        self.send_json(self.http.post(&url).json(input)).await
    }

    pub async fn list_geo_units(
        &self,
        parent: Option<&str>,
        tier: Option<GovernanceTier>,
        limit: i64,
    ) -> SinResult<Vec<GeoUnitRecord>> {
        let url = format!("{}/api/v1/geo", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(p) = parent {
            params.push(("parent", p.to_string()));
        }
        if let Some(t) = tier {
            params.push(("tier", t.as_str().to_string()));
        }
        let resp: Value = self.send_json(self.http.get(&url).query(&params)).await?;
        let arr = resp
            .get("geo_units")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        Ok(serde_json::from_value(arr)?)
    }

    pub async fn diversity(
        &self,
        focus: DiversityFocus,
        with_db: bool,
    ) -> SinResult<DiversityReport> {
        let url = format!("{}/api/v1/diversity", self.base_url);
        let params = vec![
            ("focus", focus.as_str().to_string()),
            ("with_db", with_db.to_string()),
        ];
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn db_health(&self) -> SinResult<DbHealthReport> {
        let url = format!("{}/api/v1/db/health", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn db_sanity(&self) -> SinResult<DbSanityReport> {
        let url = format!("{}/api/v1/db/sanity", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn db_tables(&self, limit: i64) -> SinResult<DbTablesPreviewReport> {
        let url = format!("{}/api/v1/db/tables", self.base_url);
        let params = vec![("limit", limit.to_string())];
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn sources_freshness(
        &self,
        family: Option<&str>,
        status: Option<&str>,
        limit: i64,
    ) -> SinResult<SourcesFreshnessReport> {
        let url = format!("{}/api/v1/sources/freshness", self.base_url);
        let mut params = vec![("limit", limit.to_string())];
        if let Some(f) = family {
            params.push(("family", f.to_string()));
        }
        if let Some(s) = status {
            params.push(("status", s.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn sources_check(&self, family: &str) -> SinResult<SourcesCheckReport> {
        let url = format!("{}/api/v1/sources/check", self.base_url);
        let params = vec![("family", family.to_string())];
        self.send_json(self.http.post(&url).query(&params)).await
    }

    pub async fn sources_completeness(&self) -> SinResult<SourcesCompletenessReport> {
        let url = format!("{}/api/v1/sources/completeness", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn doctor(&self) -> SinResult<DoctorReport> {
        let url = format!("{}/api/v1/doctor", self.base_url);
        self.send_json(self.http.get(&url)).await
    }

    pub async fn doctor_fix(&self) -> SinResult<DoctorFixReport> {
        let url = format!("{}/api/v1/doctor/fix", self.base_url);
        self.send_json(self.http.post(&url)).await
    }

    pub async fn anomaly_triage(
        &self,
        flag: Option<&str>,
        area: Option<&str>,
        indicator: Option<&str>,
        limit: i64,
    ) -> SinResult<AnomalyTriageReport> {
        let url = format!("{}/api/v1/anomalies", self.base_url);
        let mut params: Vec<(&str, String)> = vec![("limit", limit.to_string())];
        if let Some(f) = flag {
            params.push(("flag", f.to_string()));
        }
        if let Some(a) = area {
            params.push(("area", a.to_string()));
        }
        if let Some(i) = indicator {
            params.push(("indicator", i.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn list_feedback(
        &self,
        filter: &InsightFeedbackFilter,
    ) -> SinResult<InsightFeedbackListResponse> {
        let url = format!("{}/api/v1/feedback", self.base_url);
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(slug) = &filter.slug {
            params.push(("slug", slug.clone()));
        }
        if let Some(status) = &filter.status {
            params.push(("status", status.clone()));
        }
        if let Some(limit) = filter.limit {
            params.push(("limit", limit.to_string()));
        }
        self.send_json(self.http.get(&url).query(&params)).await
    }

    pub async fn submit_feedback(
        &self,
        input: &InsightFeedbackInput,
    ) -> SinResult<InsightFeedbackRecord> {
        let url = format!("{}/api/v1/public/feedback", self.base_url);
        self.send_json(self.http.post(&url).json(input)).await
    }

    pub async fn resolve_feedback(
        &self,
        feedback_id: &str,
        input: &InsightFeedbackResolveInput,
    ) -> SinResult<InsightFeedbackRecord> {
        let url = format!("{}/api/v1/feedback/{}", self.base_url, feedback_id);
        self.send_json(self.http.patch(&url).json(input)).await
    }

    pub async fn ping(&self) -> SinResult<Value> {
        let health = self.health().await?;
        let auth_required = health
            .get("auth_required")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        let auth_verified = if auth_required || self.api_key.is_some() {
            let probe = self
                .todos(&TodoQuery {
                    ready_only: true,
                    ..Default::default()
                })
                .await;
            match probe {
                Ok(_) => "verified",
                Err(e) => return Err(e),
            }
        } else {
            "not_required"
        };

        Ok(json!({
            "ok": true,
            "base_url": self.base_url,
            "auth_required": auth_required,
            "auth_status": auth_verified,
            "health": health,
        }))
    }
}
