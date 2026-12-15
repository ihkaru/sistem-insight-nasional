use std::collections::HashMap;
use std::fs;
use std::path::Path;

use pulldown_cmark::{Options, Parser, html};
use serde::Serialize;
use sin_core::{EditorialCatalogEntryDoc, load_editorial_catalog};

use crate::services::SinRuntime;
use crate::services::charts::{ChartFigure, build_charts_for_slug};

#[derive(Debug, Clone, Serialize)]
pub struct EditorialCardView {
    pub slug: String,
    pub title: String,
    pub short_title: String,
    pub wave: u8,
    pub wave_label: String,
    pub audience: String,
    #[serde(skip)]
    pub phase_ref: String,
    pub epistemic_mode: String,
    pub deadline_note: String,
    pub summary: String,
    pub featured: bool,
    pub roles: Vec<String>,
    pub roles_csv: String,
    pub is_internal_team: bool,
    pub feedback_count: i64,
    pub reading_minutes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct TocItem {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeckSlideView {
    pub index: usize,
    pub total: usize,
    pub kind: String,
    pub kicker: String,
    pub title: String,
    pub body_html: String,
    pub speaker_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArticleSectionBlock {
    pub id: String,
    pub index: usize,
    pub title: String,
    pub body_html: String,
    pub speaker_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompiledArticle {
    pub card: EditorialCardView,
    #[serde(skip)]
    pub source_path: String,
    pub intro_html: String,
    pub body_html: String,
    pub toc: Vec<TocItem>,
    pub charts: Vec<ChartFigure>,
    pub sections: Vec<ArticleSectionBlock>,
    pub slides: Vec<DeckSlideView>,
    pub word_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiveMacroStrip {
    pub pdrb_q1_yoy: String,
    pub pdrb_q1_adhb: String,
    pub pdrb_quarter_label: String,
    pub tpt_2026: String,
    pub kemiskinan_2025: String,
    pub kemiskinan_year: String,
    pub ipm_2026: String,
    pub doctor_badge: String,
    pub total_observations: String,
}

pub fn build_catalog_cards(
    repo_root: &Path,
    feedback_counts: &HashMap<String, i64>,
) -> Vec<EditorialCardView> {
    let Ok(catalog) = load_editorial_catalog(repo_root) else {
        return Vec::new();
    };
    catalog
        .entries
        .iter()
        .map(|entry| {
            let full_path = repo_root.join(&entry.relative_path);
            let words = fs::read_to_string(&full_path)
                .map(|s| s.split_whitespace().count())
                .unwrap_or(240);
            let reading_minutes = (words / 180).max(1);
            EditorialCardView {
                slug: entry.slug.clone(),
                title: entry.title.clone(),
                short_title: entry.short_title.clone(),
                wave: entry.wave,
                wave_label: entry.wave_label.clone(),
                audience: entry.audience.clone(),
                phase_ref: entry.phase_ref.clone(),
                epistemic_mode: entry.epistemic_mode.clone(),
                deadline_note: entry.deadline_note.clone(),
                summary: entry.summary.clone(),
                featured: entry.featured,
                roles: entry.roles.clone(),
                roles_csv: entry.roles.join(","),
                is_internal_team: entry.is_internal_team,
                feedback_count: *feedback_counts.get(&entry.slug).unwrap_or(&0),
                reading_minutes,
            }
        })
        .collect()
}

pub fn load_compiled_article(
    repo_root: &Path,
    slug: &str,
    feedback_count: i64,
) -> Option<CompiledArticle> {
    let catalog = load_editorial_catalog(repo_root).ok()?;
    let entry = catalog.entries.iter().find(|e| e.slug == slug)?;
    let full_path = repo_root.join(&entry.relative_path);
    let raw_md = fs::read_to_string(&full_path).ok()?;
    let charts = build_charts_for_slug(repo_root, slug);
    Some(compile_markdown_article(entry, &raw_md, feedback_count, charts))
}

pub fn compile_markdown_article(
    entry: &EditorialCatalogEntryDoc,
    raw_md: &str,
    feedback_count: i64,
    charts: Vec<ChartFigure>,
) -> CompiledArticle {
    let cleaned_md = sanitize_public_editorial_markdown(raw_md);
    let word_count = cleaned_md.split_whitespace().count();
    let reading_minutes = (word_count / 180).max(1);

    let (intro_md, body_md, toc, raw_sections) = parse_sections_and_strip_h1(&cleaned_md);
    let intro_html = if intro_md.trim().is_empty() {
        String::new()
    } else {
        render_safe_markdown_html(&intro_md)
    };
    let body_html = render_safe_markdown_html(&body_md);

    let total_slides = 1 + charts.len() + raw_sections.len() + 1; // Cover + Charts + N sections + Confirmation slide
    let mut slides = Vec::with_capacity(total_slides);
    slides.push(DeckSlideView {
        index: 1,
        total: total_slides,
        kind: "cover".to_string(),
        kicker: entry.wave_label.clone(),
        title: entry.title.clone(),
        body_html: format!(
            "<p class=\"deck-lead\">{}</p><div class=\"deck-meta-row\"><span>Audiens: <strong>{}</strong></span><span>Mode: <strong>{}</strong></span><span>Tenggat: <strong>{}</strong></span></div>",
            escape_html(&entry.summary),
            escape_html(&entry.audience),
            escape_html(&entry.epistemic_mode),
            escape_html(&entry.deadline_note),
        ),
        speaker_note: format!(
            "Buka paparan untuk {}. Tekankan bahwa materi ini berstatus {} dan terbuka untuk koreksi lapangan sebelum pengesahan.",
            entry.audience, entry.epistemic_mode
        ),
    });

    for (c_idx, chart) in charts.iter().enumerate() {
        let slide_no = 2 + c_idx;
        let caveat_html = chart
            .caveat
            .as_deref()
            .map(|c| format!("<p class=\"chart-caveat\">{}</p>", escape_html(c)))
            .unwrap_or_default();
        slides.push(DeckSlideView {
            index: slide_no,
            total: total_slides,
            kind: "content".to_string(),
            kicker: format!("Visualisasi {:02} · {}", c_idx + 1, entry.short_title),
            title: chart.title.clone(),
            body_html: format!(
                "<p class=\"chart-sub\">{}</p><div class=\"chart-svg-wrap\">{}</div>{}<p class=\"chart-source\">{}</p>",
                escape_html(&chart.subtitle),
                chart.svg_html,
                caveat_html,
                escape_html(&chart.source_citation),
            ),
            speaker_note: format!("Paparkan grafik {}: {}. {}", chart.title, chart.subtitle, chart.source_citation),
        });
    }

    let mut section_blocks = Vec::with_capacity(raw_sections.len());
    for (idx, (anchor, sec_title, sec_md)) in raw_sections.into_iter().enumerate() {
        let slide_no = 2 + charts.len() + idx;
        let rendered = render_safe_markdown_html(&sec_md);
        let note = extract_speaker_note(&sec_title, &sec_md);
        section_blocks.push(ArticleSectionBlock {
            id: anchor,
            index: idx + 1,
            title: sec_title.clone(),
            body_html: rendered.clone(),
            speaker_note: note.clone(),
        });
        slides.push(DeckSlideView {
            index: slide_no,
            total: total_slides,
            kind: "content".to_string(),
            kicker: format!("Bagian {:02} · {}", idx + 1, entry.short_title),
            title: sec_title,
            body_html: rendered,
            speaker_note: note,
        });
    }

    slides.push(DeckSlideView {
        index: total_slides,
        total: total_slides,
        kind: "feedback".to_string(),
        kicker: "Konfirmasi & Masukan Lapangan".to_string(),
        title: "Apakah Angka & Rekomendasi Ini Sudah Sesuai Kondisi Lapangan?".to_string(),
        body_html: "<p class=\"deck-lead\">Catat koreksi angka, penyesuaian bahasa, atau konteks program OPD dan desa langsung dari layar ini. Seluruh masukan diterima langsung oleh tim penyusun BPS Mempawah.</p>".to_string(),
        speaker_note: "Berikan 2–3 menit bagi peserta rapat untuk mengetik koreksi atau meminta tambahan indikator melalui form konfirmasi di slide ini (tanpa mengetik NIK/data pribadi warga).".to_string(),
    });

    CompiledArticle {
        card: EditorialCardView {
            slug: entry.slug.to_string(),
            title: entry.title.to_string(),
            short_title: entry.short_title.to_string(),
            wave: entry.wave,
            wave_label: entry.wave_label.to_string(),
            audience: entry.audience.to_string(),
            phase_ref: entry.phase_ref.to_string(),
            epistemic_mode: entry.epistemic_mode.to_string(),
            deadline_note: entry.deadline_note.to_string(),
            summary: entry.summary.to_string(),
            featured: entry.featured,
            roles: entry.roles.iter().map(|r| (*r).to_string()).collect(),
            roles_csv: entry.roles.join(","),
            is_internal_team: entry.is_internal_team,
            feedback_count,
            reading_minutes,
        },
        source_path: entry.relative_path.to_string(),
        intro_html,
        body_html,
        toc,
        charts,
        sections: section_blocks,
        slides,
        word_count,
    }
}

pub async fn load_live_macro_strip_live(runtime: &SinRuntime) -> LiveMacroStrip {
    let mut strip = load_live_macro_strip(&runtime.repo_root);
    if let Ok(store) = runtime.store().await
        && let Ok(qr) = store.quality_report(None, None).await
    {
        if qr.total_observations > 0 {
            strip.total_observations = format_id_int(qr.total_observations as u64);
        }
        if qr.total_checks > 0 {
            strip.doctor_badge = format!(
                "{}/{} Pemeriksaan Kualitas Lulus",
                qr.passed_checks, qr.total_checks
            );
        }
    }
    strip
}

pub fn load_live_macro_strip(repo_root: &Path) -> LiveMacroStrip {
    let fallback = LiveMacroStrip {
        pdrb_q1_yoy: "—".into(),
        pdrb_q1_adhb: "—".into(),
        pdrb_quarter_label: "TW III 2026*".into(),
        tpt_2026: "—".into(),
        kemiskinan_2025: "—".into(),
        kemiskinan_year: "2026".into(),
        ipm_2026: "—".into(),
        doctor_badge: "Verifikasi Berjalan".into(),
        total_observations: "0".into(),
    };

    let bridge_path =
        repo_root.join("docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json");
    let Ok(raw) = fs::read_to_string(bridge_path) else {
        return fallback;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return fallback;
    };

    let passed = val["doctorSummary"]["passedChecks"].as_u64().unwrap_or(0);
    let total = val["doctorSummary"]["totalChecks"].as_u64().unwrap_or(0);
    let obs = val["doctorSummary"]["totalObservations"].as_u64().unwrap_or(0);

    let mut pdrb_yoy = fallback.pdrb_q1_yoy;
    let mut pdrb_adhb = fallback.pdrb_q1_adhb;
    let pdrb_quarter_label = match val["pdrbLatestQuarter"]["period"].as_str() {
        Some(p) if p.contains("Triwulan III") => "TW III 2026*".into(),
        Some(p) if p.contains("Triwulan II") => "TW II 2026*".into(),
        Some(p) if p.contains("Triwulan I") => "TW I 2026*".into(),
        Some(p) if !p.trim().is_empty() => format!("{}*", p.trim()),
        _ => fallback.pdrb_quarter_label,
    };
    if let Some(rows) = val["pdrbLatestQuarter"]["rows"].as_array() {
        if let Some(mpw) = rows
            .iter()
            .find(|r| r["refAreaCode"].as_str() == Some("6104"))
        {
            if let Some(g) = mpw["yoyGrowthPct"].as_f64() {
                pdrb_yoy = format!("+{:.2}%", g).replace('.', ",");
            }
            if let Some(a) = mpw["adhbMiliar"].as_f64() {
                pdrb_adhb = format!("Rp {} M", format_id_decimal(a));
            }
        }
    }

    let mut ipm = fallback.ipm_2026;
    let mut tpt = fallback.tpt_2026;
    let mut miskin = fallback.kemiskinan_2025;
    let mut miskin_yr = fallback.kemiskinan_year;
    if let Some(reals) = val["rpjmdRealizations"].as_array() {
        for r in reals {
            let id = r["rpjmdId"].as_str().unwrap_or("");
            if let Some(v) = r["latestValue"].as_f64() {
                match id {
                    "rpjmd.08" => ipm = format!("{:.2}", v).replace('.', ","),
                    "rpjmd.25" => {
                        miskin = format!("{:.2}%", v).replace('.', ",");
                        if let Some(p) = r["latestPeriod"].as_str() {
                            miskin_yr = p.to_string();
                        }
                    }
                    "rpjmd.26" => tpt = format!("{:.2}%", v).replace('.', ","),
                    _ => {}
                }
            }
        }
    }

    LiveMacroStrip {
        pdrb_q1_yoy: pdrb_yoy,
        pdrb_q1_adhb: pdrb_adhb,
        pdrb_quarter_label,
        tpt_2026: tpt,
        kemiskinan_2025: miskin,
        kemiskinan_year: miskin_yr,
        ipm_2026: ipm,
        doctor_badge: format!("{passed}/{total} Pemeriksaan Kualitas Lulus"),
        total_observations: format_id_int(obs),
    }
}

/// Strips internal repository phase IDs, risk/principle codes, raw DB/API identifiers,
/// and internal simulation logs when rendering markdown documents for public BPS/Pemda/Desa audiences.
pub fn sanitize_public_editorial_markdown(raw_md: &str) -> String {
    let mut s = raw_md.to_string();

    // 0. Strip leading YAML frontmatter (`---\n...\n---`) if present
    let trimmed_start = s.trim_start();
    if let Some(after_open) = trimmed_start.strip_prefix("---\n") {
        if let Some(end_idx) = after_open.find("\n---") {
            s = after_open[end_idx + 4..].trim_start_matches('\n').to_string();
        }
    }

    // 0b. Strip HTML comments (`<!-- ... -->`) so internal editorial notes never leak
    while let Some(start) = s.find("<!--") {
        if let Some(end_rel) = s[start + 4..].find("-->") {
            s.replace_range(start..start + 4 + end_rel + 3, "");
        } else {
            s.truncate(start);
            break;
        }
    }

    // 1. Replace known technical tokens & raw API/table identifiers with natural BPS/Pemda Indonesian
    let exact_replacements = [
        ("T1_DESKRIPTIF_TANPA_KLAIM_SEBAB", "Mode Deskriptif (Tanpa Klaim Sebab-Akibat)"),
        ("T2_TERKONFIRMASI_PAKAR", "Terkonfirmasi Pakar BPS & OPD"),
        ("panel_attrition_partial_release", "rilis parsial (belum lengkap seluruh kab/kota)"),
        ("revision_vintage_asymmetry", "perbedaan versi revisi triwulanan"),
        ("child_exceeds_parent_additive", "ketidaksesuaian penjumlahan rincian vs total"),
        ("BPS WebAPI (`bps.pdrb_adhb_tw`, faset `price_basis=ADHB`)", "BPS (PDRB ADHB Triwulanan)"),
        ("BPS WebAPI (`bps.pdrb_adhk_tw`, faset `price_basis=ADHK`, `base_year=2010`)", "BPS (PDRB ADHK 2010 Triwulanan)"),
        ("BPS WebAPI (`bps.pdrb_yoy_tw`, faset `growth_basis=yoy`)", "BPS (Pertumbuhan PDRB y-on-y)"),
        ("BPS WebAPI (`bps.lpe`, `6100:459`)", "BPS Provinsi Kalbar"),
        ("BPS WebAPI Sakernas (`bps.tpt`, `6100:51`)", "BPS (Sakernas)"),
        ("BPS WebAPI Sakernas (`bps.tpak`)", "BPS (Sakernas)"),
        ("BPS WebAPI Susenas (`bps.miskin`, `6100:40`)", "BPS (Susenas)"),
        ("BPS WebAPI Susenas (`bps.gini`, `6100:41`)", "BPS (Susenas)"),
        ("(y-on-y, `bps.6104.v656`)", "(y-on-y)"),
        ("dari `bps.6104.v656`", "dari publikasi PDRB triwulanan BPS Mempawah"),
        ("`bps.6100.v243`", "publikasi IPM BPS"),
        ("bps.6100.v243", "publikasi IPM BPS"),
        ("`bps.ipm`", "data IPM BPS"),
        ("bps.ipm", "data IPM BPS"),
        ("`bps.miskin`", "data kemiskinan BPS"),
        ("bps.miskin", "data kemiskinan BPS"),
        ("`bps.tpt`", "data TPT BPS"),
        ("bps.tpt", "data TPT BPS"),
        ("`bps.tpak`", "data TPAK BPS"),
        ("bps.tpak", "data TPAK BPS"),
        ("`bps.gini`", "data rasio gini BPS"),
        ("bps.gini", "data rasio gini BPS"),
        ("`bps.lpe`", "data pertumbuhan ekonomi BPS"),
        ("bps.lpe", "data pertumbuhan ekonomi BPS"),
        ("`dssd.2.11.000004`", "data sektoral terverifikasi"),
        ("dssd.2.11.000004", "data sektoral terverifikasi"),
        ("Bersih (`flags=[]`)", "Terverifikasi Bersih"),
        ("2025 bersih (`flags=[]`)", "2025 Terverifikasi"),
        (" (`rpjmd.21`)", ""),
        (" (`rpjmd.25`)", ""),
        (" (`rpjmd.26`)", ""),
        (" (`rpjmd.22`)", ""),
        (" (`rpjmd.08`)", ""),
        (" (`rpjmd.10`)", ""),
        (" (`rpjmd.04`)", ""),
        (" (`rpjmd.17`)", ""),
        ("(`rpjmd.21`)", ""),
        ("(`rpjmd.25`)", ""),
        ("(`rpjmd.26`)", ""),
        ("(`rpjmd.22`)", ""),
        ("(`rpjmd.04`)", ""),
        ("(`rpjmd.10`)", ""),
        ("(`rpjmd.17`)", ""),
        ("`rpjmd.21`, `rpjmd.25`, `rpjmd.26`", "Pertumbuhan Ekonomi, Kemiskinan, & TPT"),
        ("`rpjmd.04`", "Indikator RPJMD"),
        ("`rpjmd.10`", "Indikator RPJMD"),
        ("`rpjmd.17`", "Indikator RPJMD"),
        ("rpjmd.04", "Indikator RPJMD"),
        ("rpjmd.10", "Indikator RPJMD"),
        ("rpjmd.17", "Indikator RPJMD"),
        ("(`SDSN [10210029]`)", "(data ketenagakerjaan OPD)"),
        ("SDSN [10210029]", "data ketenagakerjaan OPD"),
        ("(`SDSN [10410162]`)", "(data sektoral OPD)"),
        ("SDSN [10410162]", "data sektoral OPD"),
        ("Wilkerstat 2026_1", "Pemetaan Wilkerstat BPS 2026"),
        ("live-db-bridge.json", "basis data terverifikasi"),
        ("`bun run release:gate`", "pemeriksaan kualitas pra-rilis"),
        ("bun run release:gate", "pemeriksaan kualitas pra-rilis"),
        ("`bun run epss:map`", "pemetaan kesiapan EPSS"),
        ("bun run epss:map", "pemetaan kesiapan EPSS"),
        ("`bun run insight:brief`", "penyusunan ringkasan eksekutif"),
        ("bun run insight:brief", "penyusunan ringkasan eksekutif"),
        ("`bun run scorecard:opd`", "pembuatan kartu skor OPD"),
        ("bun run scorecard:opd", "pembuatan kartu skor OPD"),
        ("`bun run srn:watch`", "pemantauan rilis data resmi"),
        ("bun run srn:watch", "pemantauan rilis data resmi"),
        ("`bun run brief:tpid`", "penyusunan bahan rapat TPID"),
        ("bun run brief:tpid", "penyusunan bahan rapat TPID"),
        ("`sin anomalies`", "pemeriksaan anomali data"),
        ("sin anomalies", "pemeriksaan anomali data"),
        ("`sin doctor`", "pemeriksaan kesiapan sistem"),
        ("sin doctor", "pemeriksaan kesiapan sistem"),
        ("`sin ingest`", "pemutakhiran data resmi"),
        ("sin ingest", "pemutakhiran data resmi"),
        ("`sin quality`", "uji kualitas data"),
        ("sin quality", "uji kualitas data"),
        ("via sin live DB", "melalui basis data resmi"),
        ("`sin`", "basis data resmi"),
        ("Basis data sentral basis data sentral", "Basis data resmi"),
        ("basis data otomatis basis data sentral", "basis data otomatis"),
        ("(RISK-07 / EA-10 — 0/26 dosier indikator terisi oleh pakar)", "(Analisis deskriptif — menunggu konfirmasi pakar BPS & OPD)"),
        ("(`RISK-07` / `EA-10` — 0/26 dosier indikator terisi oleh pakar)", "(Analisis deskriptif — menunggu konfirmasi pakar BPS & OPD)"),
        ("(`RISK-07`)", ""),
        ("`RISK-07`", "prinsip kehati-hatian kausal"),
        ("`RISK-17`", "prinsip netralitas dan transparansi metodologi"),
        ("`RISK-18`", "risiko ketergantungan pada satu personel"),
        ("`RISK-19`", "kesenjangan literasi digital OPD"),
        ("`EA-02`", "ketentuan privasi data individu"),
        ("`EA-04`", "prinsip konteks pakar"),
        ("`EA-09`", "prinsip efisiensi kegiatan rutin"),
        ("`EA-10`", "protokol kesiapan jawaban cepat"),
        ("`PH-0041D`", "simulasi respons cepat"),
        ("`PH-0019P`", "prioritas indikator gelombang pertama"),
        ("`PH-0019Y`", "kerja sama BPS–Diskominfo"),
        ("`PH-0019Z`", "paket dokumen tata kelola 2026"),
        ("`PH-0073..PH-0078`", "program 4 Desa Cantik"),
        ("[MENUNGGU KONFIRMASI HUMAN — ", "[Menunggu Konfirmasi — "),
        ("`[dokumen-lokal]`", ""),
        ("[dokumen-lokal]", ""),
        ("`[praktisi]`", ""),
        ("[praktisi]", ""),
        ("`[teks]`", ""),
        ("[teks]", ""),
        ("`[sekunder]`", ""),
        ("[sekunder]", ""),
        ("`[hipotesis]`", ""),
        ("[hipotesis]", ""),
        ("`[AGENT]`", ""),
        ("[AGENT]", ""),
        ("`[HUMAN]`", "validasi tim BPS & OPD"),
        ("`[HYBRID]`", ""),
        ("`HUMAN`", "Tim BPS & OPD"),
        ("`AGENT`", "Otomatis"),
        ("pra-kerja otonom", "Draf uji lapangan"),
        ("`kerangka` (`0/26` terisi oleh pakar BPS & OPD)", "draf awal (menunggu pengisian pakar BPS & OPD)"),
    ];
    for (from, to) in exact_replacements {
        s = s.replace(from, to);
    }

    // 2. Filter internal metadata blockquotes and internal simulation/log sections from public Article view
    let mut cleaned_lines = Vec::new();
    let mut skip_section = false;
    for line in s.lines() {
        let trimmed = line.trim();

        // Skip internal simulation-log or slide-outline sections (Article mode already has 1-click Deck!)
        if trimmed.starts_with("## ") {
            if trimmed.contains("Kerangka 5 Slide")
                || trimmed.contains("Catatan Pengukuran Waktu Simulasi")
            {
                skip_section = true;
                continue;
            } else {
                skip_section = false;
            }
        }
        if skip_section {
            continue;
        }

        // Skip internal top-of-file status/epistemic blockquotes (article.html renders the clean masthead strip)
        if trimmed.starts_with("> **Status:**")
            || trimmed.starts_with("> **Mode Epistemik:**")
            || trimmed.starts_with("> **Tanggal Pembuatan:**")
            || trimmed.starts_with("> **Jalur Data:**")
        {
            continue;
        }

        let mut l = line.to_string();
        for prefix in ["PH-", "RISK-", "EA-"] {
            while let Some(pos) = l.find(prefix) {
                let end = l[pos + prefix.len()..]
                    .find(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-')
                    .map(|off| pos + prefix.len() + off)
                    .unwrap_or(l.len());
                l.replace_range(pos..end, "");
            }
        }
        cleaned_lines.push(
            l.replace("()", "")
                .replace("( )", "")
                .replace("``", "")
                .replace("  ", " "),
        );
    }
    cleaned_lines.join("\n")
}

fn parse_sections_and_strip_h1(raw_md: &str) -> (String, String, Vec<TocItem>, Vec<(String, String, String)>) {
    let mut intro_lines = Vec::new();
    let mut body_lines = Vec::new();
    let mut toc = Vec::new();
    let mut sections: Vec<(String, String, String)> = Vec::new();
    let mut current_section: Option<(String, String)> = None;
    let mut current_buf: Vec<String> = Vec::new();
    let mut skipped_first_h1 = false;

    for line in raw_md.lines() {
        if !skipped_first_h1 && line.starts_with("# ") {
            skipped_first_h1 = true;
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            if let Some((prev_anchor, prev_title)) = current_section.take() {
                sections.push((prev_anchor, prev_title, current_buf.join("\n")));
                current_buf.clear();
            }
            let clean = heading.trim().to_string();
            let anchor = slugify_anchor(&clean);
            toc.push(TocItem {
                id: anchor.clone(),
                title: clean.clone(),
            });
            current_section = Some((anchor.clone(), clean));
            body_lines.push(format!("<a id=\"{anchor}\" class=\"sec-anchor\"></a>"));
            body_lines.push(line.to_string());
            continue;
        }

        body_lines.push(line.to_string());
        if current_section.is_some() {
            current_buf.push(line.to_string());
        } else {
            intro_lines.push(line.to_string());
        }
    }

    if let Some((prev_anchor, prev_title)) = current_section {
        sections.push((prev_anchor, prev_title, current_buf.join("\n")));
    }

    if sections.is_empty() {
        sections.push((
            "ringkasan-dokumen".to_string(),
            "Ringkasan Dokumen".to_string(),
            body_lines.join("\n"),
        ));
        intro_lines.clear();
    }

    (intro_lines.join("\n"), body_lines.join("\n"), toc, sections)
}

fn render_safe_markdown_html(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(md, opts);
    let mut html_out = String::with_capacity(md.len() + 256);
    html::push_html(&mut html_out, parser);

    // Wrap tables in responsive horizontal-scroll container (DESIGN.md Mobile-First Table Rule)
    html_out
        .replace("<table>", "<div class=\"table-wrap\"><table>")
        .replace("</table>", "</table></div>")
}

fn extract_speaker_note(title: &str, md: &str) -> String {
    let first_line = md
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('|') && !l.starts_with("---") && !l.starts_with('>'))
        .unwrap_or("Sampaikan poin inti bagian ini dengan tenang dan konfirmasi kesesuaiannya dengan kondisi lapangan.");
    let cleaned = first_line
        .trim_start_matches(['-', '*', '1', '2', '3', '4', '5', '.', ' '])
        .replace("**", "");
    format!("Fokus {}: {}", title, cleaned.chars().take(220).collect::<String>())
}

fn slugify_anchor(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "bagian".to_string()
    } else {
        trimmed.to_string()
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn format_id_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn format_id_decimal(v: f64) -> String {
    let int_part = v.trunc() as u64;
    let frac = ((v.fract().abs()) * 100.0).round() as u64;
    format!("{},{:02}", format_id_int(int_part), frac % 100)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn compiles_markdown_into_responsive_html_and_one_click_deck_slides() {
        let catalog = load_editorial_catalog(&repo_root()).unwrap();
        let entry = &catalog.entries[0];
        let sample = "# Judul Uji\n\n> Status: T1\n\n## 1. Angka Utama\n\n| Indikator | Nilai |\n|---|---|\n| PDRB | 8,25% |\n\n## 2. Rekomendasi\n\n- Uji lapangan segera.\n";
        let compiled = compile_markdown_article(entry, sample, 2, Vec::new());
        assert_eq!(compiled.toc.len(), 2);
        assert_eq!(compiled.slides.len(), 4); // cover + 2 sections + feedback slide
        assert!(compiled.body_html.contains("<div class=\"table-wrap\"><table>"));
        assert_eq!(compiled.slides[0].kind, "cover");
        assert_eq!(compiled.slides[3].kind, "feedback");
        assert_eq!(compiled.card.feedback_count, 2);
    }

    #[test]
    fn every_catalog_slug_is_unique_and_valid() {
        let catalog = load_editorial_catalog(&repo_root()).unwrap();
        let mut seen = std::collections::HashSet::new();
        for item in &catalog.entries {
            assert!(seen.insert(item.slug.clone()), "duplicate slug {}", item.slug);
            assert!(
                item.slug
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            );
        }
        assert!(catalog.entries.len() >= 22);
    }

    #[test]
    fn public_rendering_contains_zero_internal_repo_jargon() {
        let catalog = load_editorial_catalog(&repo_root()).unwrap();
        let entry = &catalog.entries[0];
        let dirty = "# Uji\n\n> Mode: `T1_DESKRIPTIF_TANPA_KLAIM_SEBAB` (`PH-0041D`, `RISK-07`, `EA-02`)\n\n## 1. Data\n\nFlag: `panel_attrition_partial_release`.\n";
        let compiled = compile_markdown_article(entry, dirty, 0, Vec::new());
        for forbidden in [
            "PH-0041D",
            "RISK-07",
            "EA-02",
            "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB",
            "panel_attrition_partial_release",
            "sin feedback",
        ] {
            assert!(
                !compiled.body_html.contains(forbidden),
                "leaked internal token `{forbidden}` in article body_html"
            );
            for slide in &compiled.slides {
                assert!(
                    !slide.body_html.contains(forbidden) && !slide.kicker.contains(forbidden),
                    "leaked internal token `{forbidden}` in deck slide"
                );
            }
        }
    }

    #[test]
    fn all_22_catalog_articles_render_zero_internal_jargon() {
        let root = repo_root();
        let catalog = load_editorial_catalog(&root).unwrap();
        let forbidden_tokens = [
            "PH-",
            "RISK-",
            "EA-",
            "<!--",
            "bps.",
            "dssd.",
            "rpjmd.",
            "ckan.",
            "bun run",
            "sin anomalies",
            "sin doctor",
            "sin ingest",
            "sin quality",
            "[dokumen-lokal]",
            "[praktisi]",
            "[teks]",
            "[sekunder]",
            "[hipotesis]",
            "Wilkerstat 2026_1",
            "SDSN [",
            "T1_DESKRIPTIF_TANPA_KLAIM_SEBAB",
            "panel_attrition_partial_release",
        ];
        for entry in &catalog.entries {
            let full_path = root.join(&entry.relative_path);
            let raw = std::fs::read_to_string(&full_path)
                .unwrap_or_else(|e| panic!("failed reading {}: {e}", full_path.display()));
            let compiled = compile_markdown_article(entry, &raw, 0, Vec::new());
            for forbidden in forbidden_tokens {
                assert!(
                    !compiled.body_html.contains(forbidden),
                    "article `{}` leaked `{forbidden}` in body_html",
                    entry.slug
                );
                for slide in &compiled.slides {
                    assert!(
                        !slide.body_html.contains(forbidden) && !slide.kicker.contains(forbidden),
                        "article `{}` leaked `{forbidden}` in slide `{}`",
                        entry.slug,
                        slide.title
                    );
                }
            }
        }
    }
}
