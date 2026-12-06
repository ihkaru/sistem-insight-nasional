use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use chrono::{Datelike, Duration, NaiveDate};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calendar::{
    CalendarQuery, EnrichedCalendarEvent, normalize_role_id, query_calendar, role_display_label,
};
use crate::error::{SinError, SinResult};
use crate::roadmap::{EnrichedTodoItem, ExecutorFilter, ExecutorKind, TodoQuery, query_todos};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Default)]
pub struct TimelineQuery {
    pub role: Option<String>,
    pub source: Option<String>,
    pub label: Option<String>,
    #[serde(default)]
    pub include_done: bool,
    #[serde(default)]
    pub needs_confirmation_only: bool,
    pub as_of: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TimelineItem {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub source_kind: String,       // "calendar" | "human" | "hybrid" | "agent"
    pub source_label: String,      // "Jadwal Resmi" | "Tugas Manusia" | "Kolaborasi" | "Otomatis Sistem"
    pub start_date: Option<String>, // YYYY-MM-DD
    pub end_date: Option<String>,   // YYYY-MM-DD
    pub schedule_label: String,
    pub date_certainty: String,    // "resmi" | "estimasi" | "pending"
    pub date_certainty_label: String,
    pub days_remaining: Option<i64>,
    pub status: String,            // "active" | "todo" | "done" | "pending"
    pub priority_tier: String,     // "P0-kritis" .. "P4-horizon" | "jadwal"
    pub is_ready: bool,
    pub needs_local_confirmation: bool,
    pub roles: Vec<String>,
    pub role_labels: Vec<String>,
    pub labels: Vec<String>,
    pub legal_basis: Vec<String>,
    pub gate: Option<String>,
    pub unmet_dependencies: Vec<String>,
    pub next_actions: Vec<String>,
    pub related_url: Option<String>,
    pub related_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TimelineReport {
    pub as_of: String,
    pub sort_order: String,
    pub total_items: usize,
    pub scheduled_count: usize,
    pub unscheduled_count: usize,
    pub counts_by_source: HashMap<String, usize>,
    pub counts_by_role: HashMap<String, usize>,
    pub available_labels: Vec<String>,
    pub filter: TimelineQuery,
    pub items: Vec<TimelineItem>,
}

fn parse_iso(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

fn last_day_of_month(year: i32, month: u32) -> NaiveDate {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .unwrap()
        .pred_opt()
        .unwrap()
}

fn clamp_start(d: NaiveDate) -> NaiveDate {
    let floor = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    if d < floor { floor } else { d }
}

fn resolve_raw_calendar_dates(
    ev: &Value,
    enriched: &EnrichedCalendarEvent,
    as_of: NaiveDate,
) -> (Option<NaiveDate>, Option<NaiveDate>, &'static str) {
    let id = enriched.id.as_str();
    let kind = enriched.kind.as_str();
    let default_cert = if enriched.needs_local_confirmation || enriched.verification == "hipotesis"
    {
        "estimasi"
    } else {
        "resmi"
    };

    if let Some(date_str) = ev.get("date").and_then(Value::as_str) {
        if let Some(end) = parse_iso(date_str) {
            let start = if end.year_ce().1 <= 2026 {
                clamp_start(end - Duration::days(24))
            } else {
                end - Duration::days(60)
            };
            return (Some(start), Some(end), default_cert);
        }
    }

    if let Some(year) = ev.get("year").and_then(Value::as_u64) {
        let y = year as i32;
        if y == 2026 {
            return (
                NaiveDate::from_ymd_opt(2026, 12, 1),
                NaiveDate::from_ymd_opt(2026, 12, 31),
                default_cert,
            );
        }
        if id == "CAL-EPSS-2028" {
            return (
                NaiveDate::from_ymd_opt(2027, 1, 1),
                NaiveDate::from_ymd_opt(2028, 9, 30),
                "estimasi",
            );
        }
        return (
            NaiveDate::from_ymd_opt(y, 1, 1),
            NaiveDate::from_ymd_opt(y, 12, 31),
            default_cert,
        );
    }

    if let Some(rule) = ev.get("rule").and_then(Value::as_object) {
        if let Some(freq) = rule.get("freq").and_then(Value::as_str) {
            match freq {
                "daily" | "weekly" => {
                    let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
                    return (Some(as_of), Some(end), default_cert);
                }
                "monthly" => {
                    let day = rule.get("day").and_then(Value::as_u64).unwrap_or(15) as u32;
                    let end = NaiveDate::from_ymd_opt(2026, 12, day.min(28)).unwrap();
                    return (Some(clamp_start(end - Duration::days(10))), Some(end), default_cert);
                }
                "min_per_year" => {
                    return (
                        NaiveDate::from_ymd_opt(2027, 1, 15),
                        NaiveDate::from_ymd_opt(2027, 6, 30),
                        "estimasi",
                    );
                }
                "yearly" => {
                    let month = rule.get("month").and_then(Value::as_u64).unwrap_or(1) as u32;
                    let year = if month == 12 { 2026 } else { 2027 };
                    let end = if let Some(day) = rule.get("day").and_then(Value::as_u64) {
                        NaiveDate::from_ymd_opt(year, month, day as u32)
                            .unwrap_or_else(|| last_day_of_month(year, month))
                    } else if let Some(week) = rule.get("week").and_then(Value::as_u64) {
                        let d = (week as u32 * 7).min(last_day_of_month(year, month).day());
                        NaiveDate::from_ymd_opt(year, month, d)
                            .unwrap_or_else(|| last_day_of_month(year, month))
                    } else {
                        last_day_of_month(year, month)
                    };
                    let start = clamp_start(end - Duration::days(21));
                    return (Some(start), Some(end), default_cert);
                }
                _ => {}
            }
        }
    }

    if kind == "relative" {
        return match id {
            "CAL-BPS-INFLASI-BULANAN" => (
                NaiveDate::from_ymd_opt(2027, 1, 1),
                NaiveDate::from_ymd_opt(2027, 1, 5),
                "estimasi",
            ),
            "CAL-BPS-PDB-TRIWULAN" => (
                NaiveDate::from_ymd_opt(2027, 1, 15),
                NaiveDate::from_ymd_opt(2027, 2, 5),
                "estimasi",
            ),
            "CAL-BPS-SAKERNAS-TPT" => (
                NaiveDate::from_ymd_opt(2027, 4, 15),
                NaiveDate::from_ymd_opt(2027, 5, 5),
                "estimasi",
            ),
            "CAL-BPS-KEMISKINAN" => (
                NaiveDate::from_ymd_opt(2027, 6, 20),
                NaiveDate::from_ymd_opt(2027, 7, 15),
                "estimasi",
            ),
            "CAL-ROMANTIK-SLA" => (
                NaiveDate::from_ymd_opt(2027, 1, 10),
                NaiveDate::from_ymd_opt(2027, 3, 31),
                "estimasi",
            ),
            _ => (None, None, "pending"),
        };
    }

    (None, None, "pending")
}

fn infer_labels(
    haystack_raw: &str,
    end_date: Option<NaiveDate>,
    priority_tier: &str,
    needs_confirm: bool,
    gate: Option<&str>,
    is_routine: bool,
) -> Vec<String> {
    let h = haystack_raw.to_ascii_lowercase();
    let mut set: Vec<&'static str> = Vec::new();
    let cutoff_2026 = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
    if priority_tier == "P0-kritis" || end_date.is_some_and(|d| d <= cutoff_2026) {
        set.push("Kritis Des 2026");
    }
    if h.contains("epss") || h.contains("tpss") || h.contains("romantik") || h.contains("sdi") {
        set.push("EPSS & SDI");
    }
    if h.contains("rpjmd") || h.contains("dosier") || h.contains("lkpj") || h.contains("lppd") || h.contains("lakip") {
        set.push("RPJMD & Kinerja");
    }
    if h.contains("renja") || h.contains("rkpd") || h.contains("apbd") || h.contains("kua") || h.contains("musrenbang") || h.contains("bpkad") {
        set.push("Perencanaan & APBD");
    }
    if h.contains("desa") || h.contains("rkp") || h.contains("sls") {
        set.push("Desa Cantik");
    }
    if h.contains("tpid") || h.contains("sp2kp") || h.contains("inflasi") || h.contains("bapokting") {
        set.push("TPID & Harga");
    }
    if is_routine {
        set.push("Rutin");
    }
    if needs_confirm {
        set.push("Perlu Konfirmasi");
    }
    if gate.is_some() {
        set.push("Gerbang A1–A3");
    }
    set.into_iter().map(ToOwned::to_owned).collect()
}

fn certainty_label(cert: &str) -> &'static str {
    match cert {
        "resmi" => "Tenggat Resmi",
        "estimasi" => "Estimasi Jendela",
        _ => "Menunggu Penetapan / Gerbang",
    }
}

fn resolve_roadmap_dates(
    item: &EnrichedTodoItem,
    cal_end_lookup: &HashMap<String, NaiveDate>,
    as_of: NaiveDate,
) -> (Option<NaiveDate>, Option<NaiveDate>, &'static str, String) {
    if item.status == "done" {
        let s = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let e = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        return (Some(s), Some(e), "resmi", "Selesai (Nov–Des 2026)".into());
    }
    if item.on_demand || item.priority_tier == "P3-on-demand" || item.priority_tier == "P4-horizon" {
        return (None, None, "pending", "Terkunci Gerbang A1–A3".into());
    }

    // Check explicit deadline_refs mapped to calendar end dates
    let mut ref_ends: Vec<NaiveDate> = Vec::new();
    for dref in &item.deadlines {
        if let Some(cal_id) = dref.split(':').next().map(str::trim) {
            if let Some(end) = cal_end_lookup.get(cal_id) {
                ref_ends.push(*end);
            }
        }
    }
    ref_ends.sort();

    if item.priority_tier == "P0-kritis" {
        let end = match item.id.as_str() {
            "PH-0019V" | "PH-0019Y" => NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            "PH-0019R" | "PH-0019T" => NaiveDate::from_ymd_opt(2026, 12, 24).unwrap(),
            "PH-0019P" => NaiveDate::from_ymd_opt(2027, 1, 31).unwrap(),
            _ => ref_ends
                .first()
                .copied()
                .unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()),
        };
        let label = format!("Target {} ({})", end.format("%d/%m/%Y"), item.priority_tier);
        return (Some(as_of), Some(end), "estimasi", label);
    }

    if let Some(end) = ref_ends.first().copied() {
        let start = if item.priority_tier == "P1-segera" {
            clamp_start(as_of + Duration::days(7))
        } else {
            clamp_start(end - Duration::days(60))
        };
        let start = if start > end { end - Duration::days(14) } else { start };
        let label = format!("Jendela s.d. {}", end.format("%d/%m/%Y"));
        return (Some(start), Some(end), "estimasi", label);
    }

    match item.priority_tier.as_str() {
        "P1-segera" => {
            let s = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
            let e = NaiveDate::from_ymd_opt(2027, 2, 28).unwrap();
            (Some(s), Some(e), "estimasi", "Target Q1 2027 (estimasi)".into())
        }
        "P2-terjadwal" => {
            let s = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
            let e = NaiveDate::from_ymd_opt(2027, 9, 30).unwrap();
            (Some(s), Some(e), "estimasi", "Siklus 2027 (estimasi)".into())
        }
        _ => (None, None, "pending", "Menunggu Penetapan / Gerbang".into()),
    }
}

pub fn query_timeline(repo_root: &Path, query: &TimelineQuery) -> SinResult<TimelineReport> {
    let as_of = query
        .as_of
        .as_deref()
        .and_then(parse_iso)
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let role_filter = match &query.role {
        Some(raw) if !raw.trim().is_empty() => {
            let norm = normalize_role_id(raw).ok_or_else(|| {
                SinError::Validation(format!(
                    "peran `{raw}` tidak dikenal (pilih: semua, pimpinan, walidata, opd, tpid, desa, bps)"
                ))
            })?;
            if norm == "semua" { None } else { Some(norm) }
        }
        _ => None,
    };

    // Load raw calendar JSON so we can resolve exact NaiveDate ranges deterministically
    let cal_raw_path = repo_root.join("docs/references/00-index/kalender-tenggat.json");
    let cal_raw_map: HashMap<String, Value> = std::fs::read_to_string(&cal_raw_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.get("events").and_then(Value::as_array).cloned())
        .map(|arr| {
            arr.into_iter()
                .filter_map(|e| {
                    let id = e.get("id")?.as_str()?.to_string();
                    Some((id, e))
                })
                .collect()
        })
        .unwrap_or_default();

    let cal_report = query_calendar(repo_root, &CalendarQuery::default())?;
    let mut cal_end_lookup: HashMap<String, NaiveDate> = HashMap::new();
    let mut all_items: Vec<TimelineItem> = Vec::new();

    for ev in cal_report.items {
        let raw_ev = cal_raw_map.get(&ev.id).cloned().unwrap_or(Value::Null);
        let (start_d, end_d, cert) = resolve_raw_calendar_dates(&raw_ev, &ev, as_of);
        if let Some(ed) = end_d {
            cal_end_lookup.insert(ev.id.clone(), ed);
        }
        let days_remaining = end_d.map(|ed| (ed - as_of).num_days());
        let is_routine = ev.window_bucket == "rutin";
        let haystack = format!("{} {} {} {}", ev.id, ev.title, ev.category, ev.legal_basis.join(" "));
        let labels = infer_labels(
            &haystack,
            end_d,
            "jadwal",
            ev.needs_local_confirmation,
            None,
            is_routine,
        );
        let (related_url, related_label) = ev
            .related_insights
            .first()
            .map(|li| (Some(format!("/insight/{}", li.slug)), Some(li.label.clone())))
            .unwrap_or((None, None));

        all_items.push(TimelineItem {
            id: ev.id,
            title: ev.title,
            summary: if ev.notes.is_empty() {
                format!("{} · {}", ev.category_label, ev.owner_labels.join(", "))
            } else {
                ev.notes
            },
            source_kind: "calendar".into(),
            source_label: "Jadwal Resmi".into(),
            start_date: start_d.map(|d| d.format("%Y-%m-%d").to_string()),
            end_date: end_d.map(|d| d.format("%Y-%m-%d").to_string()),
            schedule_label: ev.schedule_label,
            date_certainty: cert.into(),
            date_certainty_label: certainty_label(cert).into(),
            days_remaining,
            status: if end_d.is_none() {
                "pending".into()
            } else {
                "active".into()
            },
            priority_tier: if end_d.is_some_and(|d| d <= NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()) {
                "P0-kritis".into()
            } else {
                "jadwal".into()
            },
            is_ready: true,
            needs_local_confirmation: ev.needs_local_confirmation,
            roles: ev.roles,
            role_labels: ev.role_labels,
            labels,
            legal_basis: ev.legal_basis,
            gate: None,
            unmet_dependencies: Vec::new(),
            next_actions: Vec::new(),
            related_url,
            related_label,
        });
    }

    let todo_report = query_todos(
        repo_root,
        &TodoQuery {
            executor: ExecutorFilter::All,
            ready_only: false,
            wave: None,
            priority_tier: None,
            role: None,
            include_done: query.include_done,
            include_deferred: true,
        },
    )?;

    for todo in todo_report.items {
        let (start_d, end_d, cert, sched_lbl) = resolve_roadmap_dates(&todo, &cal_end_lookup, as_of);
        let days_remaining = end_d.map(|ed| (ed - as_of).num_days());
        let (source_kind, source_label) = match todo.executor {
            ExecutorKind::HumanOnly => ("human", "Tugas Manusia"),
            ExecutorKind::Hybrid => ("hybrid", "Kolaborasi"),
            ExecutorKind::AgentOnly => ("agent", "Otomatis Sistem"),
        };
        let haystack = format!("{} {} {}", todo.id, todo.title, todo.description);
        let labels = infer_labels(
            &haystack,
            end_d,
            &todo.priority_tier,
            false,
            todo.gate.as_deref(),
            false,
        );
        let role_labels = todo
            .portal_roles
            .iter()
            .map(|r| role_display_label(r).to_string())
            .collect();

        all_items.push(TimelineItem {
            id: todo.id,
            title: todo.title.replace('`', ""),
            summary: todo.description.replace('`', ""),
            source_kind: source_kind.into(),
            source_label: source_label.into(),
            start_date: start_d.map(|d| d.format("%Y-%m-%d").to_string()),
            end_date: end_d.map(|d| d.format("%Y-%m-%d").to_string()),
            schedule_label: sched_lbl,
            date_certainty: cert.into(),
            date_certainty_label: certainty_label(cert).into(),
            days_remaining,
            status: todo.status,
            priority_tier: todo.priority_tier,
            is_ready: todo.is_ready,
            needs_local_confirmation: false,
            roles: todo.portal_roles,
            role_labels,
            labels,
            legal_basis: Vec::new(),
            gate: todo.gate,
            unmet_dependencies: todo.unmet_dependencies,
            next_actions: todo.next_actions,
            related_url: todo.related_url,
            related_label: todo.related_label,
        });
    }

    // Strict Jira-style Earliest Deadline First sort:
    // 1) Scheduled before unscheduled
    // 2) end_date ASC
    // 3) start_date ASC
    // 4) id ASC
    all_items.sort_by(|a, b| {
        let a_unsched = a.end_date.is_none();
        let b_unsched = b.end_date.is_none();
        a_unsched
            .cmp(&b_unsched)
            .then_with(|| a.end_date.cmp(&b.end_date))
            .then_with(|| a.start_date.cmp(&b.start_date))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut counts_by_source: HashMap<String, usize> = HashMap::new();
    let mut counts_by_role: HashMap<String, usize> = HashMap::new();
    let mut label_counts: BTreeMap<String, usize> = BTreeMap::new();

    for it in &all_items {
        *counts_by_source.entry(it.source_kind.clone()).or_insert(0) += 1;
        for r in &it.roles {
            *counts_by_role.entry(r.clone()).or_insert(0) += 1;
        }
        for l in &it.labels {
            *label_counts.entry(l.clone()).or_insert(0) += 1;
        }
    }

    let source_filter = query
        .source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all") && !s.eq_ignore_ascii_case("semua"))
        .map(str::to_ascii_lowercase);
    let label_filter = query
        .label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all") && !s.eq_ignore_ascii_case("semua"))
        .map(str::to_ascii_lowercase);

    let filtered: Vec<TimelineItem> = all_items
        .into_iter()
        .filter(|it| {
            if let Some(rf) = role_filter {
                if !it.roles.iter().any(|r| r == rf) {
                    return false;
                }
            }
            if let Some(sf) = &source_filter {
                if &it.source_kind != sf {
                    return false;
                }
            }
            if let Some(lf) = &label_filter {
                if !it.labels.iter().any(|l| l.to_ascii_lowercase() == *lf) {
                    return false;
                }
            }
            if query.needs_confirmation_only && !it.needs_local_confirmation {
                return false;
            }
            true
        })
        .collect();

    let scheduled_count = filtered.iter().filter(|i| i.end_date.is_some()).count();
    let unscheduled_count = filtered.len().saturating_sub(scheduled_count);
    let available_labels: Vec<String> = label_counts.into_keys().collect();

    Ok(TimelineReport {
        as_of: as_of.format("%Y-%m-%d").to_string(),
        sort_order: "end_date_asc_then_start_date_asc".into(),
        total_items: filtered.len(),
        scheduled_count,
        unscheduled_count,
        counts_by_source,
        counts_by_role,
        available_labels,
        filter: query.clone(),
        items: filtered,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_sorts_strictly_by_end_date_asc_then_start_date_asc() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let report = query_timeline(
            repo_root,
            &TimelineQuery {
                as_of: Some("2026-12-06".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(report.total_items >= 80);
        assert!(report.scheduled_count > 40);
        assert!(report.unscheduled_count > 0);

        let scheduled: Vec<&TimelineItem> = report
            .items
            .iter()
            .filter(|i| i.end_date.is_some())
            .collect();
        for pair in scheduled.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert!(
                (&a.end_date, &a.start_date) <= (&b.end_date, &b.start_date),
                "sort violated: {:?} ({:?}..{:?}) before {:?} ({:?}..{:?})",
                a.id,
                a.start_date,
                a.end_date,
                b.id,
                b.start_date,
                b.end_date
            );
        }
    }
}
