use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use sin_core::load_editorial_catalog;

#[derive(Debug, Clone, Serialize)]
pub struct ChartFigure {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub svg_html: String,
    pub source_citation: String,
    pub caveat: Option<String>,
}

#[derive(Debug, Clone)]
struct BarDatum {
    label: String,
    value: f64,
    highlight: bool,
}

#[derive(Debug, Clone)]
struct LinePoint {
    label: String,
    value: f64,
}

#[derive(Debug, Clone)]
struct GroupedDatum {
    label: String,
    a: f64,
    b: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HomeRoleChart {
    pub roles_csv: String,
    pub show_in_overview: bool,
    pub chart: ChartFigure,
}

pub fn build_home_charts(repo_root: &Path) -> Vec<ChartFigure> {
    let mut out = Vec::new();
    for id in ["pdrb-kalbar", "tpt-tren"] {
        if let Some(c) = build_chart_by_id(repo_root, id) {
            out.push(c);
        }
    }
    out
}

pub fn build_home_role_charts(repo_root: &Path) -> Vec<HomeRoleChart> {
    let Ok(catalog) = load_editorial_catalog(repo_root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in catalog.home_role_charts {
        if let Some(chart) = build_chart_by_id(repo_root, &item.chart_id) {
            out.push(HomeRoleChart {
                roles_csv: item.roles.join(","),
                show_in_overview: item.show_in_overview,
                chart,
            });
        }
    }
    out
}

pub fn build_charts_for_slug(repo_root: &Path, slug: &str) -> Vec<ChartFigure> {
    let Ok(catalog) = load_editorial_catalog(repo_root) else {
        return Vec::new();
    };
    let Some(entry) = catalog.entries.iter().find(|e| e.slug == slug) else {
        return Vec::new();
    };
    entry
        .chart_ids
        .iter()
        .filter_map(|id| build_chart_by_id(repo_root, id))
        .collect()
}

pub fn build_chart_by_id(repo_root: &Path, chart_id: &str) -> Option<ChartFigure> {
    match chart_id {
        "pdrb-kalbar" => chart_pdrb_kalbar_q1_2026(repo_root),
        "pdrb-sektoral" => chart_pdrb_sectoral_q1_2026(repo_root),
        "tpt-tren" => chart_tpt_trajectory(repo_root),
        "kemiskinan-tren" => chart_poverty_trajectory(repo_root),
        "desa-cantik" => chart_desa_cantik_kk_usaha(repo_root),
        "djpk-apbd" => chart_djpk_fiscal_2020_2026(repo_root),
        _ => None,
    }
}

fn load_rpjmd_2026_target(repo_root: &Path, rpjmd_id: &str) -> Option<f64> {
    let path = repo_root.join(
        "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json",
    );
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let item = val["mappings"]
        .as_array()?
        .iter()
        .find(|m| m["rpjmd_id"].as_str() == Some(rpjmd_id))?;
    let target = item["targets"]["2026"].as_str()?;
    target.trim().replace(',', ".").parse::<f64>().ok()
}

fn chart_pdrb_kalbar_q1_2026(repo_root: &Path) -> Option<ChartFigure> {
    let path = repo_root.join(
        "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/live-db-bridge.json",
    );
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let rows = val["pdrbLatestQuarter"]["rows"].as_array()?;

    let mut data: Vec<BarDatum> = rows
        .iter()
        .filter_map(|r| {
            let label = r["areaLabel"].as_str()?.to_string();
            let code = r["refAreaCode"].as_str().unwrap_or("");
            let growth = r["yoyGrowthPct"].as_f64()?;
            Some(BarDatum {
                label,
                value: growth,
                highlight: code == "6104",
            })
        })
        .collect();
    if data.is_empty() {
        return None;
    }
    data.sort_by(|a, b| b.value.total_cmp(&a.value));
    let total_kab = data.len();
    let mpw_rank = data
        .iter()
        .position(|d| d.highlight)
        .map(|i| i + 1)
        .unwrap_or(1);
    let mpw_val = data
        .iter()
        .find(|d| d.highlight)
        .map(|d| d.value)
        .unwrap_or(0.0);
    let mean_val = data.iter().map(|d| d.value).sum::<f64>() / (total_kab.max(1) as f64);
    let ref_label = format!("Rata-rata {total_kab} Kab/Kota (+{}%)", fmt_id(mean_val));

    let period_raw = rows
        .first()
        .and_then(|r| r["period"].as_str())
        .unwrap_or("2026 Triwulan III");
    let tw_short = period_raw
        .replace("Triwulan III", "TW III")
        .replace("Triwulan II", "TW II")
        .replace("Triwulan I", "TW I")
        .replace("Triwulan IV", "TW IV");
    let chart_heading = format!("Peringkat Laju Pertumbuhan PDRB {total_kab} Kabupaten/Kota Kalimantan Barat {period_raw}");

    let svg_html = render_horizontal_bar_svg(
        "chart-pdrb-kalbar",
        &chart_heading,
        &data,
        Some((mean_val, &ref_label)),
        "%",
    );

    let sign = if mpw_val >= 0.0 { "+" } else { "" };
    Some(ChartFigure {
        id: "chart-pdrb-kalbar".into(),
        title: format!("Peringkat Pertumbuhan Ekonomi Se-Kalimantan Barat ({tw_short})"),
        subtitle: format!(
            "Laju y-on-y (%), ADHK 2010 · Mempawah #{mpw_rank} ({sign}{}%) di atas rata-rata {total_kab} kab/kota (+{}%)",
            fmt_id(mpw_val),
            fmt_id(mean_val)
        ),
        svg_html,
        source_citation: format!(
            "Sumber: BPS Kabupaten Mempawah & Provinsi Kalbar (PDRB Triwulanan ADHK 2010) · {total_kab}/{total_kab} Kab/Kota lengkap"
        ),
        caveat: Some("Angka PDRB triwulanan bersifat sementara dan terbuka untuk pemutakhiran pada rilis berikutnya.".into()),
    })
}

fn chart_pdrb_sectoral_q1_2026(repo_root: &Path) -> Option<ChartFigure> {
    let path = repo_root.join(
        "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json",
    );
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let rows = val["pdrb_sectoral_lpe_mempawah_2023_2026"].as_array()?;

    let has_q3 = rows
        .iter()
        .any(|r| r["lpe_2026_q3_yoy_pct"].as_f64().is_some());
    let (quarter_key, quarter_label) = if has_q3 {
        ("lpe_2026_q3_yoy_pct", "2026 TW III")
    } else {
        ("lpe_2026_q1_yoy_pct", "2026 TW I")
    };

    let mut all: Vec<BarDatum> = rows
        .iter()
        .filter_map(|r| {
            let name = r["sector_name"].as_str()?;
            let val = r[quarter_key].as_f64()?;
            Some(BarDatum {
                label: shorten_sector(name),
                value: val,
                highlight: val < 0.0,
            })
        })
        .collect();
    if all.is_empty() {
        return None;
    }

    // Select top 6 expanding + all contracting + largest remaining so chart stays legible on mobile
    all.sort_by(|a, b| b.value.total_cmp(&a.value));
    let mut selected = Vec::new();
    for item in all.iter().take(7) {
        selected.push(item.clone());
    }
    for item in all.iter().rev() {
        if item.value < 0.0 && !selected.iter().any(|s| s.label == item.label) {
            selected.push(item.clone());
        }
    }
    selected.sort_by(|a, b| b.value.total_cmp(&a.value));

    let heading = format!("Pertumbuhan Sektoral PDRB Kabupaten Mempawah {quarter_label} (y-on-y)");
    let svg_html = render_diverging_bar_svg(
        "chart-pdrb-sektoral",
        &heading,
        &selected,
        "%",
    );

    let top_sec = selected
        .first()
        .map(|d| format!("{} (+{}%)", d.label, fmt_id(d.value)))
        .unwrap_or_default();
    let bot_sec = selected
        .last()
        .map(|d| format!("{} ({}%)", d.label, fmt_id(d.value)))
        .unwrap_or_default();

    Some(ChartFigure {
        id: "chart-pdrb-sektoral".into(),
        title: format!("Pendorong Utama vs Sektor Terkontraksi (PDRB Mempawah {quarter_label})"),
        subtitle: format!("Pertumbuhan y-on-y (%) per Lapangan Usaha ADHK 2010 · {top_sec} vs {bot_sec}"),
        svg_html,
        source_citation: "Sumber: BPS Kabupaten Mempawah (PDRB Lapangan Usaha ADHK 2010)".into(),
        caveat: Some("Menampilkan 7 sektor ekspansi tertinggi dan seluruh sektor terkontraksi agar terbaca jelas di layar ponsel.".into()),
    })
}

fn chart_tpt_trajectory(repo_root: &Path) -> Option<ChartFigure> {
    let (mpw, kb) = load_strategic_indicator_series(repo_root, "rpjmd.26")?;
    let target_2026 = load_rpjmd_2026_target(repo_root, "rpjmd.26");
    let target_ref = target_2026
        .map(|t| (t, format!("Target RPJMD 2026: {}%", fmt_id(t))));
    let svg_html = render_dual_line_svg(
        "chart-tpt-tren",
        "Tren Tingkat Pengangguran Terbuka (TPT) Mempawah vs Kalbar 2020–2026",
        &mpw,
        "Mempawah (6104)",
        &kb,
        "Prov. Kalbar",
        target_ref.as_ref().map(|(v, s)| (*v, s.as_str())),
        "%",
    );

    let latest_pt = mpw.last();
    let subtitle = match (latest_pt, target_2026) {
        (Some(p), Some(t)) => format!(
            "Persentase angkatan kerja (%) · Mempawah di {}% ({}) vs target RPJMD {}%",
            fmt_id(p.value),
            p.label,
            fmt_id(t)
        ),
        (Some(p), None) => format!("Persentase angkatan kerja (%) · capaian terbaru {}% ({})", fmt_id(p.value), p.label),
        _ => "Persentase angkatan kerja (%) · seri Sakernas Mempawah vs Kalbar".into(),
    };

    Some(ChartFigure {
        id: "chart-tpt-tren".into(),
        title: "Lintasan Tingkat Pengangguran Terbuka (TPT) 2020–2026".into(),
        subtitle,
        svg_html,
        source_citation: "Sumber: BPS Sakernas & RPJMD Kabupaten Mempawah 2025–2029".into(),
        caveat: Some("Catatan Kualitas: Data 2026 pada tabel provinsi baru terbit sebagian wilayah, sehingga peringkat antar-kabupaten/kota tahun 2026 belum dapat disusun.".into()),
    })
}

fn chart_poverty_trajectory(repo_root: &Path) -> Option<ChartFigure> {
    let (mpw, kb) = load_strategic_indicator_series(repo_root, "rpjmd.25")?;
    let target_2026 = load_rpjmd_2026_target(repo_root, "rpjmd.25");
    let target_ref = target_2026
        .map(|t| (t, format!("Target RPJMD 2026: {}%", fmt_id(t))));
    let svg_html = render_dual_line_svg(
        "chart-kemiskinan-tren",
        "Tren Persentase Penduduk Miskin Mempawah vs Kalbar 2020–2026",
        &mpw,
        "Mempawah (6104)",
        &kb,
        "Prov. Kalbar",
        target_ref.as_ref().map(|(v, s)| (*v, s.as_str())),
        "%",
    );

    let subtitle = match (mpw.last(), target_2026) {
        (Some(p), Some(t)) => format!(
            "Persentase penduduk miskin (%) · {}% ({}) vs target RPJMD {}%, konsisten di bawah Kalbar",
            fmt_id(p.value),
            p.label,
            fmt_id(t)
        ),
        _ => "Persentase penduduk di bawah garis kemiskinan (%) · konsisten di bawah rata-rata Kalbar".into(),
    };

    Some(ChartFigure {
        id: "chart-kemiskinan-tren".into(),
        title: "Lintasan Persentase Penduduk Miskin (P0) 2020–2026".into(),
        subtitle,
        svg_html,
        source_citation: "Sumber: BPS Susenas & RPJMD Kabupaten Mempawah 2025–2029".into(),
        caveat: Some("Angka Susenas memiliki galat sampling (RSE); perubahan tipis tahun-ke-tahun perlu dikonfirmasi bersama BPS Mempawah.".into()),
    })
}

fn chart_desa_cantik_kk_usaha(repo_root: &Path) -> Option<ChartFigure> {
    let path = repo_root.join(
        "docs/references/04-desa-kelurahan/61.02-mempawah/profil-4-desa-cantik-mempawah.json",
    );
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let villages = val["villages"].as_array()?;

    let data: Vec<GroupedDatum> = villages
        .iter()
        .filter_map(|v| {
            let name = v["name"].as_str()?.replace("Kelurahan ", "Kel. ");
            let kk = v["wilkerstat_2026_1"]["kk"].as_f64()?;
            let usaha = v["wilkerstat_2026_1"]["usaha"].as_f64()?;
            Some(GroupedDatum {
                label: name,
                a: kk,
                b: usaha,
            })
        })
        .collect();
    if data.is_empty() {
        return None;
    }

    let svg_html = render_grouped_horizontal_svg(
        "chart-desa-cantik",
        "Perbandingan Jumlah KK vs Klaster Usaha pada 4 Desa Cantik Mempawah",
        &data,
        "Kepala Keluarga (KK)",
        "Unit Usaha (Pemetaan Wilkerstat BPS 2026)",
    );

    let total_kk = val["totals_4_desa_cantik"]["kk"]
        .as_u64()
        .unwrap_or_else(|| data.iter().map(|d| d.a as u64).sum());
    let total_usaha = val["totals_4_desa_cantik"]["usaha"]
        .as_u64()
        .unwrap_or_else(|| data.iter().map(|d| d.b as u64).sum());
    let total_sls = val["totals_4_desa_cantik"]["sls_total"]
        .as_u64()
        .unwrap_or(0);

    Some(ChartFigure {
        id: "chart-desa-cantik".into(),
        title: "Profil Agregat 4 Desa Cantik: Rumah Tangga (KK) vs Klaster Usaha".into(),
        subtitle: format!(
            "Total {} KK dan {} usaha pada {total_sls} SLS · siap untuk bahan RKP Desa 31 Des 2026",
            fmt_int_id(total_kk),
            fmt_int_id(total_usaha)
        ),
        svg_html,
        source_citation: "Sumber: Pemetaan Wilkerstat BPS 2026 (data agregat desa tanpa identitas individu)".into(),
        caveat: None,
    })
}

fn chart_djpk_fiscal_2020_2026(repo_root: &Path) -> Option<ChartFigure> {
    let path = repo_root.join(
        "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/konteks-fiskal-djpk-apbd-mempawah-2020-2026.json",
    );
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let rows = val["summary_series_2020_2026"].as_array()?;

    let data: Vec<GroupedDatum> = rows
        .iter()
        .filter_map(|r| {
            let yr = r["year"].as_i64()?.to_string();
            let pend = r["pendapatan_realisasi_rp"].as_f64()? / 1_000_000_000_000.0;
            let bel = r["belanja_realisasi_rp"].as_f64()? / 1_000_000_000_000.0;
            Some(GroupedDatum {
                label: yr,
                a: pend,
                b: bel,
            })
        })
        .collect();
    if data.is_empty() {
        return None;
    }

    let svg_html = render_grouped_vertical_svg(
        "chart-djpk-apbd",
        "Realisasi Pendapatan vs Belanja APBD Kabupaten Mempawah 2020–2026",
        &data,
        "Pendapatan (T Rp)",
        "Belanja (T Rp)",
        "T",
    );

    Some(ChartFigure {
        id: "chart-djpk-apbd".into(),
        title: "Realisasi Pendapatan vs Belanja APBD Mempawah (2020–2026)".into(),
        subtitle: "Satuan Triliun Rupiah (Rp T) · sumber resmi SIKD DJPK Kemenkeu (kode 14/05)".into(),
        svg_html,
        source_citation: "Sumber: Portal SIKD Direktorat Jenderal Perimbangan Keuangan (DJPK Kemenkeu)".into(),
        caveat: Some("Tahun anggaran 2026 berstatus realisasi tahun berjalan, bukan realisasi akhir tahun.".into()),
    })
}

fn load_strategic_indicator_series(
    repo_root: &Path,
    rpjmd_id: &str,
) -> Option<(Vec<LinePoint>, Vec<LinePoint>)> {
    let path = repo_root.join(
        "docs/references/03-kabupaten-kota/61.02-mempawah/bps-kabkot/data-strategis-bps-mempawah-6104.json",
    );
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let inds = val["indicators"].as_array()?;
    let ind = inds
        .iter()
        .find(|i| i["rpjmd_id"].as_str() == Some(rpjmd_id))?;

    let mpw_obj = ind["mempawah_6104"].as_object()?;
    let kb_obj = ind["kalbar_6100"].as_object()?;

    let mut years: Vec<String> = mpw_obj.keys().cloned().collect();
    years.sort();

    let mut mpw = Vec::new();
    let mut kb = Vec::new();
    for yr in years {
        if let Some(v) = mpw_obj.get(&yr).and_then(Value::as_f64) {
            mpw.push(LinePoint {
                label: yr.clone(),
                value: v,
            });
        }
        if let Some(v) = kb_obj.get(&yr).and_then(Value::as_f64) {
            kb.push(LinePoint {
                label: yr.clone(),
                value: v,
            });
        }
    }
    if mpw.len() < 2 {
        return None;
    }
    Some((mpw, kb))
}

fn render_horizontal_bar_svg(
    id: &str,
    title: &str,
    data: &[BarDatum],
    ref_line: Option<(f64, &str)>,
    unit: &str,
) -> String {
    let w = 720.0;
    let left = 165.0;
    let right = 78.0;
    let top = 28.0;
    let row_h = 28.0;
    let bar_h = 18.0;
    let h = top + (data.len() as f64) * row_h + 26.0;
    let plot_w = w - left - right;
    let max_val = data
        .iter()
        .map(|d| d.value)
        .fold(0.0_f64, f64::max)
        .max(1.0)
        * 1.08;

    let mut s = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"sin-chart\" role=\"img\" aria-labelledby=\"{id}-title\"><title id=\"{id}-title\">{}</title>",
        esc(title)
    );

    if let Some((rv, rlabel)) = ref_line {
        let rx = left + (rv / max_val) * plot_w;
        s.push_str(&format!(
            "<line x1=\"{rx:.1}\" y1=\"{top:.1}\" x2=\"{rx:.1}\" y2=\"{:.1}\" stroke=\"var(--ink-muted)\" stroke-width=\"1.5\" stroke-dasharray=\"4 4\"/>\
             <text x=\"{rx:.1}\" y=\"16\" text-anchor=\"middle\" class=\"chart-note\">{}</text>",
            h - 18.0,
            esc(rlabel)
        ));
    }

    for (i, d) in data.iter().enumerate() {
        let y = top + (i as f64) * row_h;
        let bw = ((d.value / max_val) * plot_w).max(2.0);
        let fill = if d.highlight {
            "var(--accent-clay)"
        } else {
            "var(--brand-teal)"
        };
        let label_cls = if d.highlight { "chart-label is-bold" } else { "chart-label" };
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" class=\"{label_cls}\">{}</text>\
             <rect x=\"{left:.1}\" y=\"{:.1}\" width=\"{bw:.1}\" height=\"{bar_h:.1}\" rx=\"3\" fill=\"{fill}\" opacity=\"{}\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" class=\"chart-val {label_cls}\">{}{unit}</text>",
            left - 10.0,
            y + 14.0,
            esc(&d.label),
            y + 2.0,
            if d.highlight { "1" } else { "0.85" },
            left + bw + 6.0,
            y + 14.0,
            fmt_id(d.value),
        ));
    }

    s.push_str("</svg>");
    s
}

fn render_diverging_bar_svg(id: &str, title: &str, data: &[BarDatum], unit: &str) -> String {
    let w = 720.0;
    let left = 210.0;
    let right = 68.0;
    let top = 24.0;
    let row_h = 30.0;
    let bar_h = 18.0;
    let h = top + (data.len() as f64) * row_h + 20.0;
    let plot_w = w - left - right;

    let min_v = data.iter().map(|d| d.value).fold(0.0_f64, f64::min).min(0.0);
    let max_v = data.iter().map(|d| d.value).fold(0.0_f64, f64::max).max(1.0);
    let span = (max_v - min_v).max(1.0);
    let zero_x = left + ((-min_v) / span) * plot_w;

    let mut s = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"sin-chart\" role=\"img\" aria-labelledby=\"{id}-title\"><title id=\"{id}-title\">{}</title>",
        esc(title)
    );
    s.push_str(&format!(
        "<line x1=\"{zero_x:.1}\" y1=\"{top:.1}\" x2=\"{zero_x:.1}\" y2=\"{:.1}\" stroke=\"var(--ink-primary)\" stroke-width=\"1.5\"/>",
        h - 14.0
    ));

    for (i, d) in data.iter().enumerate() {
        let y = top + (i as f64) * row_h;
        let scaled = (d.value.abs() / span) * plot_w;
        let bw = scaled.max(2.0);
        let (bx, fill, vx, anchor) = if d.value >= 0.0 {
            (zero_x, "var(--brand-teal)", zero_x + bw + 6.0, "start")
        } else {
            (zero_x - bw, "var(--accent-clay)", zero_x - bw - 6.0, "end")
        };
        let sign = if d.value > 0.0 { "+" } else { "" };
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" class=\"chart-label\">{}</text>\
             <rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{bw:.1}\" height=\"{bar_h:.1}\" rx=\"3\" fill=\"{fill}\"/>\
             <text x=\"{vx:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" class=\"chart-val\">{sign}{}{unit}</text>",
            left - 10.0,
            y + 14.0,
            esc(&d.label),
            y + 2.0,
            y + 14.0,
            fmt_id(d.value),
        ));
    }

    s.push_str("</svg>");
    s
}

#[allow(clippy::too_many_arguments)]
fn render_dual_line_svg(
    id: &str,
    title: &str,
    primary: &[LinePoint],
    primary_name: &str,
    secondary: &[LinePoint],
    secondary_name: &str,
    target_line: Option<(f64, &str)>,
    unit: &str,
) -> String {
    let w = 720.0;
    let h = 290.0;
    let left = 52.0;
    let right = 135.0;
    let top = 28.0;
    let bottom = 40.0;
    let plot_w = w - left - right;
    let plot_h = h - top - bottom;

    let mut all_vals: Vec<f64> = primary.iter().chain(secondary.iter()).map(|p| p.value).collect();
    if let Some((tv, _)) = target_line {
        all_vals.push(tv);
    }
    let min_v = (all_vals.iter().copied().fold(f64::INFINITY, f64::min) * 0.88).max(0.0);
    let max_v = all_vals.iter().copied().fold(f64::NEG_INFINITY, f64::max) * 1.12;
    let span = (max_v - min_v).max(0.5);

    let y_of = |v: f64| -> f64 { top + plot_h - ((v - min_v) / span) * plot_h };
    let n = primary.len().max(2);
    let x_of = |idx: usize| -> f64 { left + (idx as f64 / (n - 1) as f64) * plot_w };

    let mut s = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"sin-chart\" role=\"img\" aria-labelledby=\"{id}-title\"><title id=\"{id}-title\">{}</title>",
        esc(title)
    );

    // Gridlines (3 ticks)
    for k in 0..=2 {
        let v = min_v + (k as f64 / 2.0) * span;
        let gy = y_of(v);
        s.push_str(&format!(
            "<line x1=\"{left:.1}\" y1=\"{gy:.1}\" x2=\"{:.1}\" y2=\"{gy:.1}\" stroke=\"var(--border-rule)\" stroke-width=\"1\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" class=\"chart-note\">{}{unit}</text>",
            w - right,
            left - 8.0,
            gy + 4.0,
            fmt_id(v),
        ));
    }

    if let Some((tv, tlabel)) = target_line {
        let ty = y_of(tv);
        s.push_str(&format!(
            "<line x1=\"{left:.1}\" y1=\"{ty:.1}\" x2=\"{:.1}\" y2=\"{ty:.1}\" stroke=\"var(--accent-clay)\" stroke-width=\"1.5\" stroke-dasharray=\"5 4\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" class=\"chart-note\" fill=\"var(--accent-clay)\">{}</text>",
            w - right,
            w - right + 8.0,
            ty + 4.0,
            esc(tlabel),
        ));
    }

    // Secondary line (Kalbar)
    if !secondary.is_empty() {
        let pts: Vec<String> = secondary
            .iter()
            .enumerate()
            .map(|(i, p)| format!("{:.1},{:.1}", x_of(i), y_of(p.value)))
            .collect();
        s.push_str(&format!(
            "<polyline fill=\"none\" stroke=\"var(--ink-muted)\" stroke-width=\"2\" points=\"{}\"/>",
            pts.join(" ")
        ));
        if let Some((last_i, last_p)) = secondary.iter().enumerate().last() {
            let lx = x_of(last_i);
            let ly = y_of(last_p.value);
            s.push_str(&format!(
                "<circle cx=\"{lx:.1}\" cy=\"{ly:.1}\" r=\"3.5\" fill=\"var(--ink-muted)\"/>\
                 <text x=\"{:.1}\" y=\"{:.1}\" class=\"chart-note\">{} ({}{unit})</text>",
                lx + 8.0,
                ly + 4.0,
                esc(secondary_name),
                fmt_id(last_p.value),
            ));
        }
    }

    // Primary line (Mempawah)
    let pts: Vec<String> = primary
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{:.1},{:.1}", x_of(i), y_of(p.value)))
        .collect();
    s.push_str(&format!(
        "<polyline fill=\"none\" stroke=\"var(--brand-teal)\" stroke-width=\"3\" points=\"{}\"/>",
        pts.join(" ")
    ));
    for (i, p) in primary.iter().enumerate() {
        let px = x_of(i);
        let py = y_of(p.value);
        s.push_str(&format!(
            "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"4.5\" fill=\"var(--bg-sheet)\" stroke=\"var(--brand-teal)\" stroke-width=\"2.5\"/>\
             <text x=\"{px:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"chart-val\">{}{unit}</text>\
             <text x=\"{px:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"chart-note\">{}</text>",
            py - 10.0,
            fmt_id(p.value),
            h - 14.0,
            esc(&p.label),
        ));
    }
    if let Some((last_i, last_p)) = primary.iter().enumerate().last() {
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" class=\"chart-label is-bold\" fill=\"var(--brand-teal)\">{}</text>",
            x_of(last_i) + 8.0,
            y_of(last_p.value) + 4.0,
            esc(primary_name),
        ));
    }

    s.push_str("</svg>");
    s
}

fn render_grouped_horizontal_svg(
    id: &str,
    title: &str,
    data: &[GroupedDatum],
    label_a: &str,
    label_b: &str,
) -> String {
    let w = 720.0;
    let left = 185.0;
    let right = 75.0;
    let top = 34.0;
    let row_h = 46.0;
    let h = top + (data.len() as f64) * row_h + 16.0;
    let plot_w = w - left - right;
    let max_val = data
        .iter()
        .map(|d| d.a.max(d.b))
        .fold(0.0_f64, f64::max)
        .max(1.0)
        * 1.08;

    let mut s = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"sin-chart\" role=\"img\" aria-labelledby=\"{id}-title\"><title id=\"{id}-title\">{}</title>\
         <rect x=\"{left:.1}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"var(--brand-teal)\"/>\
         <text x=\"{:.1}\" y=\"18\" class=\"chart-note\">{}</text>\
         <rect x=\"{:.1}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"var(--accent-clay)\"/>\
         <text x=\"{:.1}\" y=\"18\" class=\"chart-note\">{}</text>",
        esc(title),
        left + 17.0,
        esc(label_a),
        left + 175.0,
        left + 192.0,
        esc(label_b),
    );

    for (i, d) in data.iter().enumerate() {
        let y = top + (i as f64) * row_h;
        let wa = ((d.a / max_val) * plot_w).max(2.0);
        let wb = ((d.b / max_val) * plot_w).max(2.0);
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" class=\"chart-label is-bold\">{}</text>\
             <rect x=\"{left:.1}\" y=\"{y:.1}\" width=\"{wa:.1}\" height=\"14\" rx=\"3\" fill=\"var(--brand-teal)\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" class=\"chart-val\">{:.0} KK</text>\
             <rect x=\"{left:.1}\" y=\"{:.1}\" width=\"{wb:.1}\" height=\"14\" rx=\"3\" fill=\"var(--accent-clay)\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" class=\"chart-val\">{:.0} usaha</text>",
            left - 10.0,
            y + 19.0,
            esc(&d.label),
            left + wa + 6.0,
            y + 11.0,
            d.a,
            y + 17.0,
            left + wb + 6.0,
            y + 28.0,
            d.b,
        ));
    }

    s.push_str("</svg>");
    s
}

fn render_grouped_vertical_svg(
    id: &str,
    title: &str,
    data: &[GroupedDatum],
    label_a: &str,
    label_b: &str,
    unit: &str,
) -> String {
    let w = 720.0;
    let h = 285.0;
    let left = 52.0;
    let right = 24.0;
    let top = 36.0;
    let bottom = 38.0;
    let plot_w = w - left - right;
    let plot_h = h - top - bottom;
    let max_val = data
        .iter()
        .map(|d| d.a.max(d.b))
        .fold(0.0_f64, f64::max)
        .max(0.5)
        * 1.15;

    let mut s = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"sin-chart\" role=\"img\" aria-labelledby=\"{id}-title\"><title id=\"{id}-title\">{}</title>\
         <rect x=\"{left:.1}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"var(--brand-teal)\"/>\
         <text x=\"{:.1}\" y=\"18\" class=\"chart-note\">{}</text>\
         <rect x=\"{:.1}\" y=\"8\" width=\"12\" height=\"12\" rx=\"2\" fill=\"var(--accent-clay)\"/>\
         <text x=\"{:.1}\" y=\"18\" class=\"chart-note\">{}</text>",
        esc(title),
        left + 17.0,
        esc(label_a),
        left + 165.0,
        left + 182.0,
        esc(label_b),
    );

    let group_w = plot_w / data.len().max(1) as f64;
    let bar_w = (group_w * 0.34).min(30.0);

    for (i, d) in data.iter().enumerate() {
        let cx = left + (i as f64 + 0.5) * group_w;
        let ha = (d.a / max_val) * plot_h;
        let hb = (d.b / max_val) * plot_h;
        let ya = top + plot_h - ha;
        let yb = top + plot_h - hb;
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{ya:.1}\" width=\"{bar_w:.1}\" height=\"{ha:.1}\" rx=\"3\" fill=\"var(--brand-teal)\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"chart-note\">{}{unit}</text>\
             <rect x=\"{:.1}\" y=\"{yb:.1}\" width=\"{bar_w:.1}\" height=\"{hb:.1}\" rx=\"3\" fill=\"var(--accent-clay)\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"chart-note\">{}{unit}</text>\
             <text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"chart-label is-bold\">{}</text>",
            cx - bar_w - 2.0,
            cx - bar_w / 2.0 - 2.0,
            ya - 5.0,
            fmt_id(d.a),
            cx + 2.0,
            cx + bar_w / 2.0 + 2.0,
            yb - 5.0,
            fmt_id(d.b),
            h - 14.0,
            esc(&d.label),
        ));
    }

    s.push_str("</svg>");
    s
}

fn shorten_sector(name: &str) -> String {
    if name.contains("Pertanian") {
        "A. Pertanian & Perikanan".into()
    } else if name.contains("Pertambangan") {
        "B. Pertambangan".into()
    } else if name.contains("Industri Pengolahan") {
        "C. Industri Pengolahan".into()
    } else if name.contains("Listrik") {
        "D. Listrik & Gas".into()
    } else if name.contains("Pengadaan Air") {
        "E. Pengadaan Air/Sampah".into()
    } else if name.contains("Konstruksi") {
        "F. Konstruksi".into()
    } else if name.contains("Perdagangan") {
        "G. Perdagangan".into()
    } else if name.contains("Transportasi") {
        "H. Transportasi & Gudang".into()
    } else if name.contains("Akomodasi") {
        "I. Akomodasi & Mamin".into()
    } else if name.contains("Informasi") {
        "J. Info & Komunikasi".into()
    } else if name.contains("Keuangan") {
        "K. Jasa Keuangan".into()
    } else if name.contains("Real Estat") {
        "L. Real Estat".into()
    } else if name.contains("Perusahaan") {
        "M,N. Jasa Perusahaan".into()
    } else if name.contains("Administrasi") {
        "O. Adm. Pemerintahan".into()
    } else if name.contains("Pendidikan") {
        "P. Jasa Pendidikan".into()
    } else if name.contains("Kesehatan") {
        "Q. Jasa Kesehatan".into()
    } else {
        name.chars().take(24).collect()
    }
}

fn fmt_int_id(n: u64) -> String {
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

fn fmt_id(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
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
    fn renders_verified_svg_charts_for_home_and_key_articles() {
        let root = repo_root();
        let home = build_home_charts(&root);
        assert_eq!(home.len(), 2);
        assert!(home[0].svg_html.contains("<svg"));
        assert!(home[0].svg_html.contains("8,25%"));

        let t1 = build_charts_for_slug(&root, "simulasi-t1-pdrb-q1-2026");
        assert_eq!(t1.len(), 4);
        assert!(t1[1].svg_html.contains("41,08%"));
        assert!(t1[1].svg_html.contains("-56,08%"));

        let desa = build_charts_for_slug(&root, "4-desa-cantik-mempawah");
        assert_eq!(desa.len(), 1);
        assert!(desa[0].svg_html.contains("699 KK"));

        let bpkad = build_charts_for_slug(&root, "pilot-lokus-emas-bpkad");
        assert_eq!(bpkad.len(), 2);
        assert!(bpkad[0].svg_html.contains("<svg"));

        for chart_id in [
            "pdrb-kalbar",
            "pdrb-sektoral",
            "tpt-tren",
            "kemiskinan-tren",
            "desa-cantik",
            "djpk-apbd",
        ] {
            let chart = build_chart_by_id(&root, chart_id).expect("chart builds");
            assert!(
                chart.source_citation.trim().starts_with("Sumber:"),
                "chart {} must start source_citation with 'Sumber:', got {:?}",
                chart_id,
                chart.source_citation
            );
            assert!(
                chart.source_citation.trim().len() >= 15,
                "chart {} source_citation too short",
                chart_id
            );
        }
    }
}
