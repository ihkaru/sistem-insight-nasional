use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::error::{SinError, SinResult};

#[derive(Debug, Clone, Copy)]
struct CalmModelSpec {
    key: &'static str,
    tab_label: &'static str,
    json_rel_path: &'static str,
    generated_docs_rel_path: &'static str,
}

const CALM_MODEL_SPECS: &[CalmModelSpec] = &[
    CalmModelSpec {
        key: "to-be-l1",
        tab_label: "To-Be L1 Context",
        json_rel_path: "architecture/to-be/ssn-sdi-mempawah-to-be.architecture.json",
        generated_docs_rel_path: "docs/architecture/to-be-generated/l1/docs",
    },
    CalmModelSpec {
        key: "to-be-l2-01",
        tab_label: "L2-01 Sumber Data",
        json_rel_path: "architecture/to-be/subsystems/l2-01-sumber-data-nasional-daerah.architecture.json",
        generated_docs_rel_path: "docs/architecture/to-be-generated/l2-01/docs",
    },
    CalmModelSpec {
        key: "to-be-l2-02",
        tab_label: "L2-02 Enklave Mikro",
        json_rel_path: "architecture/to-be/subsystems/l2-02-enklave-mikro-bps.architecture.json",
        generated_docs_rel_path: "docs/architecture/to-be-generated/l2-02/docs",
    },
    CalmModelSpec {
        key: "to-be-l2-03",
        tab_label: "L2-03 Hub & Portal",
        json_rel_path: "architecture/to-be/subsystems/l2-03-hub-agent-dan-backend.architecture.json",
        generated_docs_rel_path: "docs/architecture/to-be-generated/l2-03/docs",
    },
    CalmModelSpec {
        key: "to-be-l2-04",
        tab_label: "L2-04 Delivery Hilir",
        json_rel_path: "architecture/to-be/subsystems/l2-04-delivery-hilir-epss.architecture.json",
        generated_docs_rel_path: "docs/architecture/to-be-generated/l2-04/docs",
    },
    CalmModelSpec {
        key: "as-is",
        tab_label: "As-Is Baseline",
        json_rel_path: "architecture/as-is/ssn-sdi-mempawah-as-is.architecture.json",
        generated_docs_rel_path: "docs/architecture/as-is-generated/docs",
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct CalmTimelineMomentView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub valid_from: Option<String>,
    pub target_model_key: Option<String>,
    pub adrs: Vec<String>,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmNodeView {
    pub id: String,
    pub node_type: String,
    pub name: String,
    pub description: String,
    pub drill_down_key: Option<String>,
    pub protocols: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmRelationshipView {
    pub id: String,
    pub kind: String,
    pub source_id: String,
    pub source_label: String,
    pub target_ids: Vec<String>,
    pub target_labels: Vec<String>,
    pub description: String,
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmFlowStepView {
    pub sequence: u64,
    pub relationship_id: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmFlowView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub svg_url: Option<String>,
    pub steps: Vec<CalmFlowStepView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmControlView {
    pub id: String,
    pub description: String,
    pub enforcement_status: String,
    pub legal_basis: String,
    pub principles: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmModelView {
    pub model_key: String,
    pub tab_label: String,
    pub unique_id: String,
    pub name: String,
    pub description: String,
    pub schema_url: String,
    pub layer: String,
    pub version: String,
    pub verified_date: Option<String>,
    pub implementation_status: Option<String>,
    pub cognitive_budget_max_nodes: Option<u64>,
    pub source_json_path: String,
    pub overview_svg_url: Option<String>,
    pub generated_svg_count: usize,
    pub adrs: Vec<String>,
    pub nodes: Vec<CalmNodeView>,
    pub relationships: Vec<CalmRelationshipView>,
    pub flows: Vec<CalmFlowView>,
    pub controls: Vec<CalmControlView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CalmPortalReport {
    pub schema_version: String,
    pub cli_package: String,
    pub total_models: usize,
    pub total_generated_svgs: usize,
    pub current_moment: String,
    pub timeline_moments: Vec<CalmTimelineMomentView>,
    pub models: Vec<CalmModelView>,
}

fn find_spec(model_key: &str) -> Option<CalmModelSpec> {
    CALM_MODEL_SPECS.iter().copied().find(|s| s.key == model_key)
}

fn load_url_to_model_key(repo_root: &Path) -> HashMap<String, String> {
    let mapping_path = repo_root.join("architecture/url-mapping.json");
    let Ok(raw) = fs::read_to_string(mapping_path) else {
        return HashMap::new();
    };
    let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&raw) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    for (url, local_rel) in map {
        let normalized = format!("architecture/{}", local_rel.trim_start_matches('/'));
        if let Some(spec) = CALM_MODEL_SPECS.iter().find(|s| s.json_rel_path == normalized) {
            out.insert(url, spec.key.to_string());
        }
    }
    out
}

fn count_generated_svgs(dir: &Path) -> usize {
    if !dir.is_dir() {
        return 0;
    }
    let mut total = 0usize;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total += count_generated_svgs(&p);
        } else if p.extension().and_then(|s| s.to_str()) == Some("svg")
            && p.components().any(|c| c.as_os_str() == "_diagrams")
        {
            total += 1;
        }
    }
    total
}

fn parse_timeline(
    repo_root: &Path,
    url_to_key: &HashMap<String, String>,
) -> SinResult<(String, Vec<CalmTimelineMomentView>)> {
    let timeline_path = repo_root.join("architecture/timelines/ssn-sdi-mempawah.timeline.json");
    let raw = fs::read_to_string(&timeline_path)?;
    let val: Value = serde_json::from_str(&raw)?;
    let current = val["current-moment"].as_str().unwrap_or("").to_string();

    let mut out = Vec::new();
    if let Some(moments) = val["moments"].as_array() {
        for m in moments {
            let id = m["unique-id"].as_str().unwrap_or("").to_string();
            let target_url = m["details"]["detailed-architecture"].as_str();
            let adrs = m["adrs"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            out.push(CalmTimelineMomentView {
                is_current: !current.is_empty() && id == current,
                id,
                name: m["name"].as_str().unwrap_or("").to_string(),
                description: m["description"].as_str().unwrap_or("").to_string(),
                valid_from: m["valid-from"].as_str().map(str::to_string),
                target_model_key: target_url.and_then(|u| url_to_key.get(u).cloned()),
                adrs,
            });
        }
    }
    Ok((current, out))
}

fn first_meta_string(meta: &Value, field: &str) -> Option<String> {
    meta.as_array()?
        .first()?
        .get(field)?
        .as_str()
        .map(str::to_string)
}

fn first_meta_u64(meta: &Value, field: &str) -> Option<u64> {
    meta.as_array()?.first()?.get(field)?.as_u64()
}

fn first_meta_adrs(meta: &Value) -> Vec<String> {
    meta.as_array()
        .and_then(|a| a.first())
        .and_then(|m| m.get("adrs"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn parse_model(
    repo_root: &Path,
    spec: CalmModelSpec,
    url_to_key: &HashMap<String, String>,
) -> SinResult<CalmModelView> {
    let raw = fs::read_to_string(repo_root.join(spec.json_rel_path))?;
    let val: Value = serde_json::from_str(&raw)?;
    let meta = &val["metadata"];
    let gen_dir = repo_root.join(spec.generated_docs_rel_path);

    let overview_exists = gen_dir.join("_diagrams/index-1.svg").is_file();
    let overview_svg_url = overview_exists.then(|| format!("/arsitektur/diagram/{}", spec.key));

    let mut node_names: HashMap<String, String> = HashMap::new();
    let mut nodes = Vec::new();
    if let Some(arr) = val["nodes"].as_array() {
        for n in arr {
            let id = n["unique-id"].as_str().unwrap_or("").to_string();
            let name = n["name"].as_str().unwrap_or("").to_string();
            node_names.insert(id.clone(), name.clone());
            let detail_url = n["details"]["detailed-architecture"].as_str();
            let protocols = n["interfaces"]
                .as_array()
                .map(|ifs| {
                    ifs.iter()
                        .filter_map(|i| i["protocol"].as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            nodes.push(CalmNodeView {
                id,
                node_type: n["node-type"].as_str().unwrap_or("system").to_string(),
                name,
                description: n["description"].as_str().unwrap_or("").to_string(),
                drill_down_key: detail_url.and_then(|u| url_to_key.get(u).cloned()),
                protocols,
            });
        }
    }

    let label_for = |id: &str| {
        node_names
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_string())
    };

    let mut relationships = Vec::new();
    if let Some(arr) = val["relationships"].as_array() {
        for r in arr {
            let id = r["unique-id"].as_str().unwrap_or("").to_string();
            let rt = &r["relationship-type"];
            let (kind, source_id, target_ids) = if let Some(c) = rt.get("connects") {
                let s = c["source"]["node"].as_str().unwrap_or("").to_string();
                let t = c["destination"]["node"].as_str().unwrap_or("").to_string();
                ("connects".to_string(), s, vec![t])
            } else if let Some(i) = rt.get("interacts") {
                let s = i["actor"].as_str().unwrap_or("").to_string();
                let ts = i["nodes"]
                    .as_array()
                    .map(|xs| {
                        xs.iter()
                            .filter_map(|x| x.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                ("interacts".to_string(), s, ts)
            } else if let Some(comp) = rt.get("composed-of") {
                let s = comp["container"].as_str().unwrap_or("").to_string();
                let ts = comp["nodes"]
                    .as_array()
                    .map(|xs| {
                        xs.iter()
                            .filter_map(|x| x.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                ("composed-of".to_string(), s, ts)
            } else {
                ("other".to_string(), String::new(), Vec::new())
            };

            relationships.push(CalmRelationshipView {
                id,
                kind,
                source_label: label_for(&source_id),
                source_id,
                target_labels: target_ids.iter().map(|t| label_for(t)).collect(),
                target_ids,
                description: r["description"].as_str().unwrap_or("").to_string(),
                protocol: r["protocol"].as_str().map(str::to_string),
            });
        }
    }

    let mut flows = Vec::new();
    if let Some(arr) = val["flows"].as_array() {
        for f in arr {
            let id = f["unique-id"].as_str().unwrap_or("").to_string();
            let svg_path = gen_dir.join(format!("flows/_diagrams/{id}-1.svg"));
            let svg_url = svg_path
                .is_file()
                .then(|| format!("/arsitektur/diagram/{}?flow={id}", spec.key));
            let steps = f["transitions"]
                .as_array()
                .map(|trs| {
                    trs.iter()
                        .map(|t| CalmFlowStepView {
                            sequence: t["sequence-number"].as_u64().unwrap_or(0),
                            relationship_id: t["relationship-unique-id"]
                                .as_str()
                                .unwrap_or("")
                                .to_string(),
                            description: t["description"].as_str().unwrap_or("").to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            flows.push(CalmFlowView {
                id,
                name: f["name"].as_str().unwrap_or("").to_string(),
                description: f["description"].as_str().unwrap_or("").to_string(),
                svg_url,
                steps,
            });
        }
    }

    let mut controls = Vec::new();
    if let Some(obj) = val["controls"].as_object() {
        for (cid, cval) in obj {
            let first_cfg = cval["requirements"]
                .as_array()
                .and_then(|arr| arr.first())
                .map(|r| &r["config"]);
            let legal_basis = first_cfg
                .and_then(|c| c.get("legalBasis"))
                .map(|lb| match lb {
                    Value::String(s) => s.clone(),
                    Value::Array(arr) => arr
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" · "),
                    _ => String::new(),
                })
                .unwrap_or_default();
            let principles = first_cfg
                .and_then(|c| c.get("principles"))
                .and_then(|p| p.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let status = first_cfg
                .and_then(|c| c.get("enforcementStatus"))
                .and_then(|v| v.as_str())
                .unwrap_or("enforced")
                .to_string();
            controls.push(CalmControlView {
                id: cid.clone(),
                description: cval["description"].as_str().unwrap_or("").to_string(),
                enforcement_status: status,
                legal_basis,
                principles,
            });
        }
    }

    Ok(CalmModelView {
        model_key: spec.key.to_string(),
        tab_label: spec.tab_label.to_string(),
        unique_id: val["unique-id"].as_str().unwrap_or(spec.key).to_string(),
        name: val["name"].as_str().unwrap_or(spec.tab_label).to_string(),
        description: val["description"].as_str().unwrap_or("").to_string(),
        schema_url: val["$schema"].as_str().unwrap_or("").to_string(),
        layer: first_meta_string(meta, "layer").unwrap_or_else(|| "As-Is".to_string()),
        version: first_meta_string(meta, "version").unwrap_or_else(|| "1.0.0".to_string()),
        verified_date: first_meta_string(meta, "verified-date"),
        implementation_status: first_meta_string(meta, "implementation-status"),
        cognitive_budget_max_nodes: first_meta_u64(meta, "cognitive-budget-max-nodes"),
        source_json_path: spec.json_rel_path.to_string(),
        overview_svg_url,
        generated_svg_count: count_generated_svgs(&gen_dir),
        adrs: first_meta_adrs(meta),
        nodes,
        relationships,
        flows,
        controls,
    })
}

/// Build SSoT architecture visualization & inspection report straight from `architecture/` and generated SVGs.
pub fn load_calm_portal_report(repo_root: &Path) -> SinResult<CalmPortalReport> {
    let url_to_key = load_url_to_model_key(repo_root);
    let (current_moment, timeline_moments) = parse_timeline(repo_root, &url_to_key)?;
    let mut models = Vec::with_capacity(CALM_MODEL_SPECS.len());
    for spec in CALM_MODEL_SPECS {
        models.push(parse_model(repo_root, *spec, &url_to_key)?);
    }
    let total_generated_svgs = models.iter().map(|m| m.generated_svg_count).sum();

    Ok(CalmPortalReport {
        schema_version: "https://calm.finos.org/release/1.3/meta/calm.json".to_string(),
        cli_package: "@finos/calm-cli@1.74.4".to_string(),
        total_models: models.len(),
        total_generated_svgs,
        current_moment,
        timeline_moments,
        models,
    })
}

/// Load a generated CALM SVG diagram strictly from allowlisted model keys and sanitized flow IDs.
pub fn resolve_calm_diagram_svg(
    repo_root: &Path,
    model_key: &str,
    flow_id: Option<&str>,
) -> SinResult<String> {
    let spec = find_spec(model_key)
        .ok_or_else(|| SinError::NotFound(format!("model arsitektur CALM `{model_key}` tidak dikenal")))?;
    let gen_dir = repo_root.join(spec.generated_docs_rel_path);
    let target = match flow_id {
        None => gen_dir.join("_diagrams/index-1.svg"),
        Some(fid) => {
            if fid.is_empty() || !fid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                return Err(SinError::Validation(format!(
                    "flow_id CALM tidak valid: `{fid}`"
                )));
            }
            gen_dir.join(format!("flows/_diagrams/{fid}-1.svg"))
        }
    };
    if !target.is_file() {
        return Err(SinError::NotFound(format!(
            "diagram SVG CALM tidak ditemukan pada {}",
            target.display()
        )));
    }
    Ok(fs::read_to_string(target)?)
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
    fn loads_all_six_calm_models_with_svgs_and_timeline_ssot() {
        let root = repo_root();
        let report = load_calm_portal_report(&root).expect("calm report must load");
        assert_eq!(report.total_models, 6);
        assert_eq!(report.current_moment, "moment-2026-12-foundation-live");
        assert!(report.total_generated_svgs >= 238);
        let l1 = report.models.iter().find(|m| m.model_key == "to-be-l1").unwrap();
        assert!(l1.overview_svg_url.is_some());
        assert!(l1.nodes.iter().any(|n| n.drill_down_key.as_deref() == Some("to-be-l2-03")));
        let l2_03 = report.models.iter().find(|m| m.model_key == "to-be-l2-03").unwrap();
        assert_eq!(l2_03.nodes.len(), 12);
        assert_eq!(l2_03.flows.len(), 2);
        assert!(l2_03.flows[0].svg_url.is_some());
    }

    #[test]
    fn rejects_path_traversal_on_calm_diagram_lookup() {
        let root = repo_root();
        assert!(resolve_calm_diagram_svg(&root, "../etc", None).is_err());
        assert!(resolve_calm_diagram_svg(&root, "to-be-l1", Some("../passwd")).is_err());
        let svg = resolve_calm_diagram_svg(&root, "to-be-l1", None).expect("overview svg");
        assert!(svg.contains("<svg"));
    }
}
