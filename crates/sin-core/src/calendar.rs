use std::collections::{HashMap, HashSet};
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{SinError, SinResult};

/// Canonical audience/stakeholder role presets shared across CLI (`sin calendar`, `sin todo`),
/// HTTP JSON API (`/api/v1/calendar`), and Role-First Web Portal (`/`, `/kalender`, `/peta-jalan`).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PortalRoleMeta {
    pub id: String,
    pub label: String,
    pub short_label: String,
    pub tagline: String,
    pub audience_hint: String,
    pub primary_cta_label: String,
    pub primary_cta_href: String,
}

pub fn portal_roles_catalog() -> Vec<PortalRoleMeta> {
    vec![
        PortalRoleMeta {
            id: "pimpinan".into(),
            label: "Pimpinan Daerah & Bapperida".into(),
            short_label: "Pimpinan & Bapperida".into(),
            tagline: "Ringkasan makro, pertumbuhan PDRB, capaian RPJMD, dan paparan 14 slide siap rapat.".into(),
            audience_hint: "Bupati, Sekda, Bapperida, DPRD, TAPD".into(),
            primary_cta_label: "Mulai Paparan 14 Slide".into(),
            primary_cta_href: "/deck/indikator-strategis".into(),
        },
        PortalRoleMeta {
            id: "walidata".into(),
            label: "Walidata Diskominfo".into(),
            short_label: "Walidata Diskominfo".into(),
            tagline: "Kerja sama pengolahan data bersama BPS, Rencana Aksi SDI 2027–2029, dan prosedur uji kualitas.".into(),
            audience_hint: "Diskominfo, Prakom, Statistisi, Walidata Kecamatan".into(),
            primary_cta_label: "Baca Panduan Kerja Sama BPS–Diskominfo".into(),
            primary_cta_href: "/insight/playbook-hub-and-spoke".into(),
        },
        PortalRoleMeta {
            id: "opd".into(),
            label: "OPD Produsen Data".into(),
            short_label: "OPD Produsen Data".into(),
            tagline: "Paket insight sektoral siap pakai untuk Renja/RKPD, lengkap dengan lampiran pembinaan statistik.".into(),
            audience_hint: "23 OPD, BPKAD, DPMPTSP-UKM, Dinkes, Disperindagnaker, Distan/PUPR".into(),
            primary_cta_label: "Lihat Paket Pilot BPKAD".into(),
            primary_cta_href: "/insight/pilot-lokus-emas-bpkad".into(),
        },
        PortalRoleMeta {
            id: "tpid".into(),
            label: "TPID & Pengendalian Harga".into(),
            short_label: "TPID & Harga Pangan".into(),
            tagline: "Lembar satu halaman pantauan harga pangan mingguan dan indikator penggerak ekonomi daerah.".into(),
            audience_hint: "TPID Mempawah, Disperindag, Enumerator Pasar".into(),
            primary_cta_label: "Buka Lembar Bahan Rapat TPID".into(),
            primary_cta_href: "/insight/lembar-bahan-tpid".into(),
        },
        PortalRoleMeta {
            id: "desa".into(),
            label: "Pemerintah Desa / Desa Cantik".into(),
            short_label: "Desa Cantik".into(),
            tagline: "Profil agregat rumah tangga & klaster usaha 4 Desa Cantik untuk bahan RKP Desa tanpa data individu.".into(),
            audience_hint: "Sejegi, Pasir Palembang, Kel. Pasir Wan Salim, Sungai Bakau Kecil".into(),
            primary_cta_label: "Buka Paket 4 Desa Cantik".into(),
            primary_cta_href: "/insight/4-desa-cantik-mempawah".into(),
        },
        PortalRoleMeta {
            id: "bps".into(),
            label: "Tim Pembina & Pakar BPS".into(),
            short_label: "Tim BPS & Pakar".into(),
            tagline: "Pengisian konteks pakar pada 6 indikator prioritas, peta sponsor, dan ruang kendali peta jalan.".into(),
            audience_hint: "Kepala BPS, Tim Neraca, Tim Sosial, Pembina Statistik Sektoral".into(),
            primary_cta_label: "Buka Ruang Kendali Peta Jalan".into(),
            primary_cta_href: "/peta-jalan".into(),
        },
    ]
}

pub fn normalize_role_id(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pimpinan" | "bapperida" | "pemda" | "eksekutif" => Some("pimpinan"),
        "walidata" | "diskominfo" | "kominfo" => Some("walidata"),
        "opd" | "dinas" | "produsen" => Some("opd"),
        "tpid" | "inflasi" | "harga" => Some("tpid"),
        "desa" | "desacantik" | "desa-cantik" | "pemdes" => Some("desa"),
        "bps" | "pakar" | "pembina" => Some("bps"),
        "all" | "semua" => Some("semua"),
        _ => None,
    }
}

pub fn role_display_label(role_id: &str) -> &'static str {
    match role_id {
        "pimpinan" => "Pimpinan & Bapperida",
        "walidata" => "Walidata Diskominfo",
        "opd" => "OPD Produsen Data",
        "tpid" => "TPID & Harga Pangan",
        "desa" => "Desa Cantik",
        "bps" => "Tim BPS & Pakar",
        _ => "Semua Peran",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LinkedInsightRef {
    pub slug: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CalendarQuery {
    pub role: Option<String>,
    pub category: Option<String>,
    pub verification: Option<String>,
    pub window: Option<String>,
    #[serde(default)]
    pub needs_confirmation_only: bool,
}

impl Default for CalendarQuery {
    fn default() -> Self {
        Self {
            role: None,
            category: None,
            verification: None,
            window: None,
            needs_confirmation_only: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EnrichedCalendarEvent {
    pub id: String,
    pub title: String,
    pub category: String,
    pub category_label: String,
    pub kind: String,
    pub schedule_label: String,
    pub window_bucket: String,
    pub window_label: String,
    pub sort_key: u32,
    pub verification: String,
    pub verification_label: String,
    pub needs_local_confirmation: bool,
    pub owners: Vec<String>,
    pub owner_labels: Vec<String>,
    pub roles: Vec<String>,
    pub role_labels: Vec<String>,
    pub legal_basis: Vec<String>,
    pub roadmap_refs: Vec<String>,
    pub related_insights: Vec<LinkedInsightRef>,
    pub ride_score: Option<u8>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CalendarReport {
    pub schema_version: String,
    pub last_verified: String,
    pub total_events: usize,
    pub matched_count: usize,
    pub needs_confirmation_count: usize,
    pub counts_by_role: HashMap<String, usize>,
    pub counts_by_window: HashMap<String, usize>,
    pub filter: CalendarQuery,
    pub items: Vec<EnrichedCalendarEvent>,
    pub next_actions: Vec<String>,
}

fn month_name_id(month: u64) -> &'static str {
    match month {
        1 => "Januari",
        2 => "Februari",
        3 => "Maret",
        4 => "April",
        5 => "Mei",
        6 => "Juni",
        7 => "Juli",
        8 => "Agustus",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        12 => "Desember",
        _ => "Bulan terkait",
    }
}

fn weekday_name_id(code: &str) -> &'static str {
    match code {
        "Mon" => "Senin",
        "Tue" => "Selasa",
        "Wed" => "Rabu",
        "Thu" => "Kamis",
        "Fri" => "Jumat",
        "Sat" => "Sabtu",
        "Sun" => "Minggu",
        _ => "Hari kerja",
    }
}

fn format_iso_date_id(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() == 3 {
        if let (Ok(y), Ok(m), Ok(d)) = (
            parts[0].parse::<u64>(),
            parts[1].parse::<u64>(),
            parts[2].parse::<u64>(),
        ) {
            return format!("{d} {} {y}", month_name_id(m));
        }
    }
    iso.to_string()
}

fn owner_to_roles(owner: &str) -> &'static [&'static str] {
    match owner {
        "kab-6102-kepala-daerah"
        | "kab-6102-koordinator-daerah"
        | "kab-6102-dprd"
        | "kab-6102-inspektorat" => &["pimpinan"],
        "kab-6102-walidata" | "kab-6102-walidata-pendukung-kecamatan" => &["walidata"],
        "kab-6102-opd-produsen-data" => &["opd"],
        "kab-6102-tpid"
        | "kab-6102-enumerator-pasar"
        | "kab-6102-pelaku-usaha-bapokting"
        | "prov-61-disperindag-esdm"
        | "nat-home-affairs"
        | "nat-trade-ministry" => &["tpid"],
        "desa-6102-pemdes" | "nat-village-ministry" => &["desa"],
        "kab-6102-bps" | "nat-stat-authority" => &["bps"],
        "nat-sdi-coordinator" => &["pimpinan", "walidata", "bps"],
        _ => &["bps"],
    }
}

fn fallback_owner_label(owner: &str) -> &'static str {
    match owner {
        "kab-6102-kepala-daerah" => "Kepala Daerah (Bupati/Sekda)",
        "kab-6102-koordinator-daerah" => "Bapperida (Koordinator SDI)",
        "kab-6102-walidata" => "Walidata Diskominfo",
        "kab-6102-walidata-pendukung-kecamatan" => "Walidata Pendukung Kecamatan",
        "kab-6102-opd-produsen-data" => "23 OPD Produsen Data",
        "kab-6102-bps" => "BPS Kabupaten Mempawah",
        "kab-6102-dprd" => "DPRD Kabupaten Mempawah",
        "kab-6102-inspektorat" => "Inspektorat Daerah",
        "kab-6102-tpid" => "TPID Kabupaten Mempawah",
        "kab-6102-enumerator-pasar" => "Enumerator Pasar Daerah",
        "kab-6102-pelaku-usaha-bapokting" => "Pelaku Usaha Bapokting",
        "desa-6102-pemdes" => "Pemerintah Desa / Desa Cantik",
        "prov-61-disperindag-esdm" => "Disperindag ESDM Prov. Kalbar",
        "nat-sdi-coordinator" => "Sekretariat SDI Pusat (Bappenas)",
        "nat-stat-authority" => "BPS RI",
        "nat-home-affairs" => "Kemendagri",
        "nat-trade-ministry" => "Kementerian Perdagangan",
        "nat-village-ministry" => "Kemendesa PDTT",
        _ => "Instansi Terkait",
    }
}

fn category_display_label(cat: &str) -> &'static str {
    match cat {
        "siklus-daerah" => "Perencanaan & Anggaran",
        "sdi-tata-kelola" => "Tata Kelola SDI",
        "tpid-harga" => "TPID & Harga Pangan",
        "rilis-statistik" => "Rilis Statistik BPS",
        "pembinaan-statistik" => "Pembinaan EPSS & TPSS",
        "rpjmd-target" => "Target RPJMD",
        "hukum-horizon" => "Regulasi & Horizon",
        _ => "Jadwal Lainnya",
    }
}

fn verification_display_label(ver: &str, needs_conf: bool) -> &'static str {
    if needs_conf && (ver == "hipotesis" || ver == "sumber-web-sekunder") {
        return "Perlu Konfirmasi Jadwal Lokal";
    }
    match ver {
        "teks-diarsipkan" => "Resmi Tertulis di Regulasi",
        "dokumen-lokal" => "Dokumen Lokal Daerah",
        "sumber-web-sekunder" => "Sumber Web Sekunder",
        "hipotesis" => "Perlu Konfirmasi Jadwal Lokal",
        _ => "Perlu Konfirmasi",
    }
}

fn sanitize_calendar_note(raw: &str) -> String {
    let mut s = raw.to_string();
    for (from, to) in [
        (" (lihat PH-0019D)", ""),
        (" (PH-0019E)", ""),
        (" di docs/architecture/02-high-level-risks-and-mitigations.md", ""),
        (" di kalender.md", ""),
        (" ke kalender.md", ""),
        ("estimasi repo", "estimasi awal"),
    ] {
        s = s.replace(from, to);
    }
    for prefix in ["PH-", "RISK-", "EA-"] {
        while let Some(pos) = s.find(prefix) {
            let end = s[pos + prefix.len()..]
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-')
                .map(|off| pos + prefix.len() + off)
                .unwrap_or(s.len());
            s.replace_range(pos..end, "");
        }
    }
    s.replace("()", "")
        .replace("( )", "")
        .replace("  ", " ")
        .trim()
        .to_string()
}

fn linked_insights_for_event(id: &str, category: &str) -> Vec<LinkedInsightRef> {
    let pairs: &[(&str, &str)] = match id {
        "CAL-RENCANA-AKSI-SDI-MEMPAWAH" => &[
            ("rencana-aksi-sdi-2027-2029", "Draf Rencana Aksi SDI 2027–2029"),
            ("playbook-hub-and-spoke", "Panduan Kerja Sama BPS ↔ Diskominfo"),
        ],
        "CAL-RKPDES-USULAN-KE-KABUPATEN" | "CAL-RKPDES-SUSUN" | "CAL-RKPDES-TETAP"
        | "CAL-SDGS-DESA-2030" => &[("4-desa-cantik-mempawah", "Paket Insight 4 Desa Cantik")],
        "CAL-RAKOR-INFLASI-SENIN"
        | "CAL-SP2KP-HARIAN"
        | "CAL-SP2KP-MINGGUAN"
        | "CAL-INATRADE-LAPORAN-DISTRIBUSI" => {
            &[("lembar-bahan-tpid", "Lembar Bahan Rapat Rutin TPID")]
        }
        "CAL-RENJA-SURAT-EDARAN"
        | "CAL-MUSRENBANG-KEC"
        | "CAL-MUSRENBANG-KAB"
        | "CAL-LPPD"
        | "CAL-LKPJ"
        | "CAL-SAKIP-LAKIP-SKPD" => &[
            ("ringkasan-eksekutif-pimpinan", "Ringkasan Eksekutif Pimpinan"),
            ("simulasi-t1-pdrb-q1-2026", "Ringkasan PDRB TW I 2026"),
        ],
        "CAL-EPSS-2028" | "CAL-ROMANTIK-SLA" | "CAL-TPSS-TARGET-2026" => &[
            ("sop-quality-gate-walidata", "SOP Quality Gate Walidata"),
            ("arc-opd-2027", "Templat ARC OPD 2027"),
            ("pilot-lokus-emas-bpkad", "Pilot #1 BPKAD"),
        ],
        "CAL-BPS-PDB-TRIWULAN" => &[
            ("simulasi-t1-pdrb-q1-2026", "Ringkasan PDRB TW I 2026"),
            ("dosier-21-pertumbuhan-ekonomi", "Profil Pertumbuhan Ekonomi"),
        ],
        "CAL-BPS-KEMISKINAN" => &[("dosier-25-kemiskinan", "Profil Tingkat Kemiskinan")],
        "CAL-BPS-SAKERNAS-TPT" => &[("dosier-26-tpt", "Profil TPT")],
        _ if category == "rpjmd-target" => {
            &[("ringkasan-eksekutif-pimpinan", "Ringkasan Eksekutif Pimpinan")]
        }
        _ if category == "siklus-daerah" => {
            &[("pilot-lokus-emas-bpkad", "Pilot #1 BPKAD (APBD & RKPD)")]
        }
        _ => &[],
    };
    pairs
        .iter()
        .map(|(slug, label)| LinkedInsightRef {
            slug: (*slug).to_string(),
            label: (*label).to_string(),
        })
        .collect()
}

fn build_schedule_and_window(ev: &Value) -> (String, String, String, u32) {
    let kind = ev.get("kind").and_then(Value::as_str).unwrap_or("relative");
    if let Some(date) = ev.get("date").and_then(Value::as_str) {
        let label = format_iso_date_id(date);
        if date <= "2026-12-31" && date >= "2026-12-01" {
            return (label, "des-2026".into(), "Mendesak · Des 2026".into(), 10);
        }
        if date < "2026-12-01" {
            return (
                format!("{label} (berlaku)"),
                "horizon".into(),
                "Horizon & Regulasi".into(),
                500,
            );
        }
        return (label, "horizon".into(), "Horizon 2028+ / Target".into(), 480);
    }

    if let Some(year) = ev.get("year").and_then(Value::as_u64) {
        let label = format!("Tahun {year}");
        if year == 2026 {
            return (
                "Akhir tahun 2026 (31 Des 2026)".into(),
                "des-2026".into(),
                "Mendesak · Des 2026".into(),
                15,
            );
        }
        if year == 2027 {
            return (
                label,
                "tahunan-2027".into(),
                "Target & Siklus 2027".into(),
                310,
            );
        }
        return (
            label,
            "horizon".into(),
            "Horizon 2028+ / Target".into(),
            420 + (year.saturating_sub(2028) as u32) * 10,
        );
    }

    if let Some(rule) = ev.get("rule").and_then(Value::as_object) {
        if let Some(desc) = rule.get("description").and_then(Value::as_str) {
            let (wb, wl, sk) = if kind == "relative"
                && ev.get("category").and_then(Value::as_str) == Some("hukum-horizon")
            {
                ("horizon", "Horizon & Regulasi", 520)
            } else {
                ("rutin", "Rutin & Rilis Berkala", 120)
            };
            return (desc.to_string(), wb.into(), wl.into(), sk);
        }

        let freq = rule.get("freq").and_then(Value::as_str).unwrap_or("");
        match freq {
            "daily" => {
                let time = rule.get("time").and_then(Value::as_str).unwrap_or("");
                let lbl = if time.is_empty() {
                    "Setiap hari kerja".to_string()
                } else {
                    format!("Setiap hari kerja pukul {time}")
                };
                return (lbl, "rutin".into(), "Rutin & Rilis Berkala".into(), 40);
            }
            "weekly" => {
                let days = if let Some(arr) = rule.get("weekdays").and_then(Value::as_array) {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(weekday_name_id)
                        .collect::<Vec<_>>()
                        .join(" / ")
                } else if let Some(w) = rule.get("weekday").and_then(Value::as_str) {
                    weekday_name_id(w).to_string()
                } else {
                    "Setiap minggu".to_string()
                };
                let time = rule.get("time").and_then(Value::as_str).unwrap_or("");
                let lbl = if time.is_empty() {
                    format!("Setiap minggu ({days})")
                } else {
                    format!("Setiap minggu ({days}, pukul {time})")
                };
                return (lbl, "rutin".into(), "Rutin & Rilis Berkala".into(), 50);
            }
            "monthly" => {
                let day = rule.get("day").and_then(Value::as_u64).unwrap_or(15);
                return (
                    format!("Setiap bulan tanggal {day}"),
                    "rutin".into(),
                    "Rutin & Rilis Berkala".into(),
                    60,
                );
            }
            "min_per_year" => {
                let c = rule.get("count").and_then(Value::as_u64).unwrap_or(2);
                return (
                    format!("Minimal {c} kali per tahun"),
                    "tahunan-2027".into(),
                    "Target & Siklus 2027".into(),
                    280,
                );
            }
            "yearly" => {
                let month = rule.get("month").and_then(Value::as_u64).unwrap_or(1);
                let m_name = month_name_id(month);
                let detail = if let Some(day) = rule.get("day").and_then(Value::as_u64) {
                    format!("{day} {m_name} (tiap tahun)")
                } else if let Some(week) = rule.get("week").and_then(Value::as_u64) {
                    format!("Minggu ke-{week} {m_name} (tiap tahun)")
                } else if rule.get("end_of_month").and_then(Value::as_bool) == Some(true) {
                    format!("Akhir {m_name} (tiap tahun)")
                } else {
                    format!("Bulan {m_name} (tiap tahun)")
                };
                if month == 12 {
                    return (
                        detail,
                        "des-2026".into(),
                        "Mendesak · Des 2026".into(),
                        20,
                    );
                }
                if month <= 3 {
                    return (
                        detail,
                        "q1-2027".into(),
                        "Triwulan I (Jan–Mar 2027)".into(),
                        150 + (month as u32) * 10
                            + rule.get("week").and_then(Value::as_u64).unwrap_or(4) as u32,
                    );
                }
                return (
                    detail,
                    "tahunan-2027".into(),
                    "Target & Siklus 2027".into(),
                    200 + (month as u32) * 10,
                );
            }
            _ => {}
        }
    }

    (
        "Menunggu penetapan jadwal resmi".into(),
        "horizon".into(),
        "Horizon & Regulasi".into(),
        550,
    )
}

fn load_actor_names(repo_root: &Path) -> HashMap<String, String> {
    let path = repo_root.join("docs/references/00-index/actor-registry.json");
    let Ok(raw) = std::fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return HashMap::new();
    };
    let mut map = HashMap::new();
    if let Some(actors) = v.get("actors").and_then(Value::as_array) {
        for a in actors {
            let id = a
                .get("entity_id")
                .or_else(|| a.get("id"))
                .and_then(Value::as_str);
            let name = a
                .get("display_name")
                .or_else(|| a.get("official_name"))
                .or_else(|| a.get("name"))
                .and_then(Value::as_str);
            if let (Some(id), Some(name)) = (id, name) {
                map.insert(id.to_string(), name.to_string());
            }
        }
    }
    map
}

pub fn load_calendar_events(repo_root: &Path) -> SinResult<(String, String, Vec<EnrichedCalendarEvent>)> {
    let path = repo_root.join("docs/references/00-index/kalender-tenggat.json");
    let raw = std::fs::read_to_string(&path).map_err(|_| {
        SinError::NotFound(format!(
            "kalender tenggat tidak ditemukan di `{}`",
            path.display()
        ))
    })?;
    let doc: Value = serde_json::from_str(&raw)?;
    let schema_version = doc
        .get("schema_version")
        .and_then(Value::as_str)
        .unwrap_or("1.0.0")
        .to_string();
    let last_verified = doc
        .get("last_verified")
        .and_then(Value::as_str)
        .unwrap_or("2026-12-04")
        .to_string();

    let actor_names = load_actor_names(repo_root);
    let raw_events = doc
        .get("events")
        .and_then(Value::as_array)
        .ok_or_else(|| SinError::Validation("kalender-tenggat.json tidak memiliki array `events`".into()))?;

    let mut out = Vec::with_capacity(raw_events.len());
    for ev in raw_events {
        let id = ev.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        if id.is_empty() {
            continue;
        }
        let title = ev.get("title").and_then(Value::as_str).unwrap_or(&id).to_string();
        let category = ev
            .get("category")
            .and_then(Value::as_str)
            .unwrap_or("siklus-daerah")
            .to_string();
        let kind = ev
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("relative")
            .to_string();
        let verification = ev
            .get("verification")
            .and_then(Value::as_str)
            .unwrap_or("hipotesis")
            .to_string();
        let raw_notes = ev.get("notes").and_then(Value::as_str).unwrap_or("");
        let notes = sanitize_calendar_note(raw_notes);

        let owners: Vec<String> = ev
            .get("owners")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default();

        let owner_labels: Vec<String> = if owners.is_empty() {
            vec!["Walidata, OPD, & BPS Mempawah".to_string()]
        } else {
            owners
                .iter()
                .map(|o| {
                    actor_names
                        .get(o)
                        .cloned()
                        .unwrap_or_else(|| fallback_owner_label(o).to_string())
                })
                .collect()
        };

        let mut role_set: HashSet<&'static str> = HashSet::new();
        if owners.is_empty() {
            role_set.insert("walidata");
            role_set.insert("opd");
            role_set.insert("bps");
        } else {
            for o in &owners {
                for r in owner_to_roles(o) {
                    role_set.insert(r);
                }
            }
        }
        let ordered_roles = ["pimpinan", "walidata", "opd", "tpid", "desa", "bps"];
        let roles: Vec<String> = ordered_roles
            .iter()
            .filter(|r| role_set.contains(**r))
            .map(|r| (*r).to_string())
            .collect();
        let role_labels: Vec<String> = roles
            .iter()
            .map(|r| role_display_label(r).to_string())
            .collect();

        let legal_basis: Vec<String> = ev
            .get("legal_basis")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default();

        let roadmap_refs: Vec<String> = ev
            .get("roadmap")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default();

        let ride_score = ev.get("ride").and_then(Value::as_u64).map(|v| v as u8);
        let (schedule_label, window_bucket, window_label, sort_key) = build_schedule_and_window(ev);

        let lower_note = raw_notes.to_ascii_lowercase();
        let needs_local_confirmation = verification == "hipotesis"
            || kind == "pending"
            || lower_note.contains("belum ada")
            || lower_note.contains("perlu dikonfirmasi")
            || lower_note.contains("konfirmasi ke")
            || lower_note.contains("belum diketahui")
            || lower_note.contains("belum diarsipkan");

        let verification_label =
            verification_display_label(&verification, needs_local_confirmation).to_string();
        let related_insights = linked_insights_for_event(&id, &category);

        out.push(EnrichedCalendarEvent {
            id,
            title,
            category_label: category_display_label(&category).to_string(),
            category,
            kind,
            schedule_label,
            window_bucket,
            window_label,
            sort_key,
            verification,
            verification_label,
            needs_local_confirmation,
            owners,
            owner_labels,
            roles,
            role_labels,
            legal_basis,
            roadmap_refs,
            related_insights,
            ride_score,
            notes,
        });
    }

    out.sort_by(|a, b| a.sort_key.cmp(&b.sort_key).then_with(|| a.id.cmp(&b.id)));
    Ok((schema_version, last_verified, out))
}

pub fn query_calendar(repo_root: &Path, query: &CalendarQuery) -> SinResult<CalendarReport> {
    let (schema_version, last_verified, all_events) = load_calendar_events(repo_root)?;
    let total_events = all_events.len();

    let mut counts_by_role: HashMap<String, usize> = HashMap::new();
    let mut counts_by_window: HashMap<String, usize> = HashMap::new();
    let mut needs_confirmation_count = 0usize;

    for ev in &all_events {
        if ev.needs_local_confirmation {
            needs_confirmation_count += 1;
        }
        *counts_by_window.entry(ev.window_bucket.clone()).or_insert(0) += 1;
        for r in &ev.roles {
            *counts_by_role.entry(r.clone()).or_insert(0) += 1;
        }
    }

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

    let matched: Vec<EnrichedCalendarEvent> = all_events
        .into_iter()
        .filter(|ev| {
            if let Some(rf) = role_filter {
                if !ev.roles.iter().any(|r| r == rf) {
                    return false;
                }
            }
            if let Some(cat) = &query.category {
                if !cat.trim().is_empty()
                    && !ev.category.eq_ignore_ascii_case(cat.trim())
                {
                    return false;
                }
            }
            if let Some(ver) = &query.verification {
                if !ver.trim().is_empty()
                    && !ev.verification.eq_ignore_ascii_case(ver.trim())
                {
                    return false;
                }
            }
            if let Some(win) = &query.window {
                if !win.trim().is_empty()
                    && !ev.window_bucket.eq_ignore_ascii_case(win.trim())
                {
                    return false;
                }
            }
            if query.needs_confirmation_only && !ev.needs_local_confirmation {
                return false;
            }
            true
        })
        .collect();

    let mut next_actions = Vec::new();
    if let Some(first) = matched.first() {
        next_actions.push(format!(
            "Jadwal terdekat ({}): {} — {}",
            first.schedule_label, first.id, first.title
        ));
    }
    if needs_confirmation_count > 0 {
        next_actions.push(format!(
            "Ada {needs_confirmation_count} jadwal yang masih membutuhkan konfirmasi tanggal lokal Mempawah (`sin calendar --needs-confirmation`)."
        ));
    }

    Ok(CalendarReport {
        schema_version,
        last_verified,
        total_events,
        matched_count: matched.len(),
        needs_confirmation_count,
        counts_by_role,
        counts_by_window,
        filter: query.clone(),
        items: matched,
        next_actions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_41_calendar_events_and_filters_by_role_cleanly() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let all = query_calendar(repo_root, &CalendarQuery::default()).unwrap();
        assert_eq!(all.total_events, 41);
        assert_eq!(all.matched_count, 41);
        assert!(all.needs_confirmation_count > 0);
        assert!(all.items.iter().all(|e| !e.notes.contains("PH-0019")));

        let desa = query_calendar(
            repo_root,
            &CalendarQuery {
                role: Some("desa".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(desa.matched_count >= 4);
        assert!(desa.items.iter().all(|e| e.roles.iter().any(|r| r == "desa")));

        let tpid = query_calendar(
            repo_root,
            &CalendarQuery {
                role: Some("tpid".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(tpid.matched_count >= 4);
        assert!(tpid.items.iter().all(|e| e.roles.iter().any(|r| r == "tpid")));

        let bad = query_calendar(
            repo_root,
            &CalendarQuery {
                role: Some("alien".into()),
                ..Default::default()
            },
        );
        assert!(bad.is_err());
    }
}
