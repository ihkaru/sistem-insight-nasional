use std::collections::{HashMap, HashSet};
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{SinError, SinResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecutorKind {
    HumanOnly,
    AgentOnly,
    Hybrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecutorFilter {
    All,
    HumanOnly,
    AgentOnly,
    Hybrid,
}

impl ExecutorFilter {
    pub fn parse(raw: &str) -> SinResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "semua" => Ok(Self::All),
            "human" | "human_only" | "manusia" => Ok(Self::HumanOnly),
            "agent" | "agent_only" | "agen" | "ai" => Ok(Self::AgentOnly),
            "hybrid" | "hibrida" | "bersama" => Ok(Self::Hybrid),
            other => Err(SinError::Validation(format!(
                "executor tidak dikenal `{other}` (pilih: all, human, agent, hybrid)"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RoadmapSummary {
    pub total_items: usize,
    pub done: usize,
    pub todo: usize,
    pub deferred: usize,
    pub by_executor: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RoadmapItem {
    pub id: String,
    pub wave: String,
    pub phase_file: String,
    pub executor: ExecutorKind,
    pub executor_label: String,
    pub status: String,
    pub on_demand: bool,
    pub priority_tier: String,
    pub human_roles: Vec<String>,
    pub depends_on: Vec<String>,
    pub deadline_refs: Vec<String>,
    pub goals: Vec<String>,
    pub pain_points: Vec<String>,
    pub gate: Option<String>,
    pub title: String,
    pub description: String,
    pub next_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RoadmapDocument {
    pub schema_version: String,
    pub updated: String,
    pub source_policy: Option<String>,
    pub summary: RoadmapSummary,
    pub items: Vec<RoadmapItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TodoQuery {
    pub executor: ExecutorFilter,
    pub ready_only: bool,
    pub wave: Option<String>,
    pub priority_tier: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    pub include_done: bool,
    pub include_deferred: bool,
}

impl Default for TodoQuery {
    fn default() -> Self {
        Self {
            executor: ExecutorFilter::All,
            ready_only: false,
            wave: None,
            priority_tier: None,
            role: None,
            include_done: false,
            include_deferred: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EnrichedTodoItem {
    pub id: String,
    pub wave: String,
    pub phase_file: String,
    pub executor: ExecutorKind,
    pub executor_label: String,
    pub status: String,
    pub on_demand: bool,
    pub priority_tier: String,
    pub is_ready: bool,
    pub unmet_dependencies: Vec<String>,
    pub human_roles: Vec<String>,
    #[serde(default)]
    pub portal_roles: Vec<String>,
    #[serde(default)]
    pub related_url: Option<String>,
    #[serde(default)]
    pub related_label: Option<String>,
    pub deadlines: Vec<String>,
    pub goals: Vec<String>,
    pub pain_points: Vec<String>,
    pub gate: Option<String>,
    pub title: String,
    pub description: String,
    pub next_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TodoReport {
    pub updated: String,
    pub filter: TodoQuery,
    pub matched_count: usize,
    pub ready_counts: HashMap<String, usize>,
    pub items: Vec<EnrichedTodoItem>,
    pub next_actions: Vec<String>,
}

pub fn load_roadmap(repo_root: &Path) -> SinResult<RoadmapDocument> {
    let path = repo_root.join("docs/roadmap/roadmap.json");
    let raw = std::fs::read_to_string(&path).map_err(|_| {
        SinError::NotFound(format!(
            "roadmap terstruktur tidak ditemukan di `{}`",
            path.display()
        ))
    })?;
    Ok(serde_json::from_str(&raw)?)
}

fn load_calendar_lookup(repo_root: &Path) -> HashMap<String, String> {
    let path = repo_root.join("docs/references/00-index/kalender-tenggat.json");
    let Ok(raw) = std::fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return HashMap::new();
    };
    let mut map = HashMap::new();
    if let Some(events) = v.get("events").and_then(Value::as_array) {
        for ev in events {
            let Some(id) = ev.get("id").and_then(Value::as_str) else {
                continue;
            };
            let title = ev.get("title").and_then(Value::as_str).unwrap_or(id);
            let date = ev
                .get("date")
                .and_then(Value::as_str)
                .map(|d| format!("{d} — {title}"))
                .unwrap_or_else(|| title.to_string());
            map.insert(id.to_string(), format!("{id}: {date}"));
        }
    }
    map
}

fn tier_rank(tier: &str) -> u8 {
    match tier {
        "P0-kritis" => 0,
        "P1-segera" => 1,
        "P2-terjadwal" => 2,
        "P3-on-demand" => 3,
        "P4-horizon" => 4,
        _ => 5,
    }
}

fn infer_portal_roles(item: &RoadmapItem) -> Vec<String> {
    let haystack = format!(
        "{} {} {} {}",
        item.human_roles.join(" "),
        item.title,
        item.description,
        item.wave
    )
    .to_ascii_lowercase();
    let mut set = HashSet::new();
    if haystack.contains("bupati")
        || haystack.contains("sekda")
        || haystack.contains("bapperida")
        || haystack.contains("pimpinan")
        || haystack.contains("sponsor")
        || haystack.contains("dprd")
        || haystack.contains("rkpd")
        || haystack.contains("lkpj")
        || haystack.contains("rpjmd")
    {
        set.insert("pimpinan");
    }
    if haystack.contains("diskominfo")
        || haystack.contains("walidata")
        || haystack.contains("bank oneda")
        || haystack.contains("hub-and-spoke")
        || haystack.contains("prakom")
        || haystack.contains("sdi")
    {
        set.insert("walidata");
    }
    if haystack.contains("opd")
        || haystack.contains("bpkad")
        || haystack.contains("dpmptsp")
        || haystack.contains("dinkes")
        || haystack.contains("disperindag")
        || haystack.contains("dinsos")
        || haystack.contains("distan")
        || haystack.contains("dpupr")
        || haystack.contains("produsen")
    {
        set.insert("opd");
    }
    if haystack.contains("tpid") || haystack.contains("inflasi") || haystack.contains("sp2kp") {
        set.insert("tpid");
    }
    if haystack.contains("desa") || haystack.contains("rkpdes") || haystack.contains("sls") {
        set.insert("desa");
    }
    if haystack.contains("bps")
        || haystack.contains("epss")
        || haystack.contains("tpss")
        || haystack.contains("dosier")
        || haystack.contains("deck")
        || haystack.contains("arsitek")
        || set.is_empty()
    {
        set.insert("bps");
    }
    ["pimpinan", "walidata", "opd", "tpid", "desa", "bps"]
        .iter()
        .filter(|r| set.contains(**r))
        .map(|r| (*r).to_string())
        .collect()
}

fn related_portal_link(phase_id: &str) -> Option<(&'static str, &'static str)> {
    match phase_id {
        "PH-0019V" | "PH-0019X" => Some(("/deck/indikator-strategis", "Buka Paparan 14 Slide")),
        "PH-0019P" => Some(("/insight/dosier-21-pertumbuhan-ekonomi", "Buka 6 Dosier Pakar")),
        "PH-0019Y" => Some(("/insight/playbook-hub-and-spoke", "Panduan BPS ↔ Diskominfo")),
        "PH-0019Z" => Some(("/insight/rencana-aksi-sdi-2027-2029", "Draf Rencana Aksi SDI")),
        "PH-0041D" => Some(("/insight/simulasi-t1-pdrb-q1-2026", "Simulasi PDRB TW I 2026")),
        "PH-0019M" => Some(("/insight/lembar-bahan-tpid", "Lembar Bahan Rapat TPID")),
        "PH-0019S" | "PH-0019Q" => Some(("/insight/peta-sponsor-peran", "Peta Sponsor Peran")),
        "PH-0019G" | "PH-0035" => Some(("/insight/ringkasan-eksekutif-pimpinan", "Ringkasan Pimpinan")),
        "PH-0019D" | "PH-0019E" => Some(("/kalender", "Buka Kalender Tenggat")),
        "PH-0037" => Some(("/insight/pilot-lokus-emas-bpkad", "Pilot #1 BPKAD")),
        "PH-0038" => Some(("/insight/pilot-lokus-emas-dpmptsp", "Pilot #2 DPMPTSP-UKM")),
        "PH-0039" => Some(("/insight/pilot-dinkes-rsud", "Pilot #3 Dinkes & RSUD")),
        "PH-0040" => Some(("/insight/pilot-disperindagnaker-dinsos", "Pilot #4 Naker & Dinsos")),
        "PH-0041" => Some(("/insight/pilot-distan-dpupr-disperkimtan", "Pilot #5 Distan & PUPR")),
        id if id.starts_with("PH-007") => Some(("/insight/4-desa-cantik-mempawah", "Paket 4 Desa Cantik")),
        _ => None,
    }
}

pub fn query_todos(repo_root: &Path, query: &TodoQuery) -> SinResult<TodoReport> {
    let doc = load_roadmap(repo_root)?;
    let cal = load_calendar_lookup(repo_root);
    let role_filter = match &query.role {
        Some(raw) if !raw.trim().is_empty() => {
            let norm = crate::calendar::normalize_role_id(raw).ok_or_else(|| {
                SinError::Validation(format!(
                    "peran `{raw}` tidak dikenal (pilih: semua, pimpinan, walidata, opd, tpid, desa, bps)"
                ))
            })?;
            if norm == "semua" { None } else { Some(norm) }
        }
        _ => None,
    };
    let done_ids: HashSet<&str> = doc
        .items
        .iter()
        .filter(|i| i.status == "done")
        .map(|i| i.id.as_str())
        .collect();

    let mut ready_counts: HashMap<String, usize> = HashMap::from([
        ("human_only".into(), 0),
        ("agent_only".into(), 0),
        ("hybrid".into(), 0),
    ]);

    let mut enriched = Vec::new();
    for item in &doc.items {
        let unmet: Vec<String> = item
            .depends_on
            .iter()
            .filter(|dep| !done_ids.contains(dep.as_str()))
            .cloned()
            .collect();
        let is_ready = item.status == "todo" && unmet.is_empty();

        if is_ready {
            let key = match item.executor {
                ExecutorKind::HumanOnly => "human_only",
                ExecutorKind::AgentOnly => "agent_only",
                ExecutorKind::Hybrid => "hybrid",
            };
            *ready_counts.entry(key.to_string()).or_insert(0) += 1;
        }

        if item.status == "done" && !query.include_done {
            continue;
        }
        if item.status == "deferred" && !query.include_deferred {
            continue;
        }
        if query.ready_only && !is_ready {
            continue;
        }

        let exec_match = match query.executor {
            ExecutorFilter::All => true,
            ExecutorFilter::HumanOnly => item.executor == ExecutorKind::HumanOnly,
            ExecutorFilter::AgentOnly => item.executor == ExecutorKind::AgentOnly,
            ExecutorFilter::Hybrid => item.executor == ExecutorKind::Hybrid,
        };
        if !exec_match {
            continue;
        }

        let portal_roles = infer_portal_roles(item);
        if let Some(rf) = role_filter {
            if !portal_roles.iter().any(|r| r == rf) {
                continue;
            }
        }

        if let Some(wave_filter) = &query.wave {
            if !item
                .wave
                .to_ascii_lowercase()
                .contains(&wave_filter.to_ascii_lowercase())
            {
                continue;
            }
        }
        if let Some(tier_filter) = &query.priority_tier {
            if !item
                .priority_tier
                .to_ascii_lowercase()
                .starts_with(&tier_filter.to_ascii_lowercase())
            {
                continue;
            }
        }

        let deadlines = item
            .deadline_refs
            .iter()
            .map(|r| cal.get(r).cloned().unwrap_or_else(|| r.clone()))
            .collect();
        let (related_url, related_label) = related_portal_link(&item.id)
            .map(|(u, l)| (Some(u.to_string()), Some(l.to_string())))
            .unwrap_or((None, None));

        enriched.push(EnrichedTodoItem {
            id: item.id.clone(),
            wave: item.wave.clone(),
            phase_file: item.phase_file.clone(),
            executor: item.executor,
            executor_label: item.executor_label.clone(),
            status: item.status.clone(),
            on_demand: item.on_demand,
            priority_tier: item.priority_tier.clone(),
            is_ready,
            unmet_dependencies: unmet,
            human_roles: item.human_roles.clone(),
            portal_roles,
            related_url,
            related_label,
            deadlines,
            goals: item.goals.clone(),
            pain_points: item.pain_points.clone(),
            gate: item.gate.clone(),
            title: item.title.clone(),
            description: item.description.clone(),
            next_actions: item.next_actions.clone(),
        });
    }

    enriched.sort_by(|a, b| {
        tier_rank(&a.priority_tier)
            .cmp(&tier_rank(&b.priority_tier))
            .then_with(|| b.is_ready.cmp(&a.is_ready))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut next_actions = Vec::new();
    if let Some(first) = enriched.first() {
        next_actions.push(format!(
            "Prioritas teratas ({:?}): {} — {}",
            first.executor, first.id, first.title
        ));
    }
    next_actions.push("Gunakan `--fields id,title,executor,priority_tier,next_actions` untuk keluaran ringkas hemat token".into());

    Ok(TodoReport {
        updated: doc.updated,
        filter: query.clone(),
        matched_count: enriched.len(),
        ready_counts,
        items: enriched,
        next_actions,
    })
}

/// Apply `--fields` projection mask on JSON items array to protect LLM context windows.
pub fn mask_items(value: &Value, fields: &[String]) -> Value {
    if fields.is_empty() {
        return value.clone();
    }
    let allowed: HashSet<&str> = fields.iter().map(String::as_str).collect();
    let Some(mut root) = value.as_object().cloned() else {
        return value.clone();
    };
    if let Some(Value::Array(items)) = root.get("items") {
        let masked: Vec<Value> = items
            .iter()
            .map(|item| {
                if let Value::Object(map) = item {
                    let mut out = Map::new();
                    for (k, v) in map {
                        if allowed.contains(k.as_str()) {
                            out.insert(k.clone(), v.clone());
                        }
                    }
                    Value::Object(out)
                } else {
                    item.clone()
                }
            })
            .collect();
        root.insert("items".into(), Value::Array(masked));
    }
    Value::Object(root)
}
