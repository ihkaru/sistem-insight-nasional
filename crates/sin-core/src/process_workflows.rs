use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{SinError, SinResult};

pub const PROCESSES_CATALOG_REL: &str = "architecture/processes/mempawah-decision-workflows.json";
pub const ACTOR_REGISTRY_REL: &str = "docs/references/00-index/actor-registry.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessProcessDecisionPoint {
    pub id: String,
    pub title: String,
    pub window: String,
    pub forum: String,
    pub decision_owner_entity_id: String,
    pub supporting_entity_ids: Vec<String>,
    pub actionable_levers: Vec<String>,
    pub required_evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessProcessWorkflow {
    pub id: String,
    pub title: String,
    pub category: String,
    pub cycle: String,
    pub upstream_inputs: Vec<String>,
    pub decision_points: Vec<BusinessProcessDecisionPoint>,
    pub legal_basis: Vec<String>,
    pub linked_epss_codes: Vec<String>,
    pub linked_routes: Vec<String>,
    pub known_context_gaps: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct BusinessProcessCatalog {
    workflows: Vec<BusinessProcessWorkflow>,
}

fn collect_entity_ids(value: &Value, out: &mut HashSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(id) = map.get("entity_id").and_then(Value::as_str) {
                out.insert(id.to_string());
            }
            for child in map.values() {
                collect_entity_ids(child, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_entity_ids(item, out);
            }
        }
        _ => {}
    }
}

/// Cross-check every actor entity_id referenced in process workflows against canonical actor-registry.json.
/// Returns Ok(true) when registry is present and validated, Ok(false) if omitted from a minimal runtime image.
pub fn validate_workflow_actors(
    repo_root: &Path,
    workflows: &[BusinessProcessWorkflow],
) -> SinResult<bool> {
    let reg_path = repo_root.join(ACTOR_REGISTRY_REL);
    let Ok(raw) = fs::read_to_string(&reg_path) else {
        return Ok(false);
    };
    let val: Value = serde_json::from_str(&raw)?;
    let mut known_ids = HashSet::new();
    collect_entity_ids(&val, &mut known_ids);

    for wf in workflows {
        for dp in &wf.decision_points {
            if !known_ids.contains(&dp.decision_owner_entity_id) {
                return Err(SinError::Validation(format!(
                    "proses `{}` titik `{}` memakai decision_owner_entity_id `{}` yang tidak ada di actor-registry.json",
                    wf.id, dp.id, dp.decision_owner_entity_id
                )));
            }
            for sup in &dp.supporting_entity_ids {
                if !known_ids.contains(sup) {
                    return Err(SinError::Validation(format!(
                        "proses `{}` titik `{}` memakai supporting_entity_id `{}` yang tidak ada di actor-registry.json",
                        wf.id, dp.id, sup
                    )));
                }
            }
        }
    }
    Ok(true)
}

/// Load and validate Bird's-Eye View Business Process as Code workflows from architecture/processes/.
pub fn load_business_processes(
    repo_root: &Path,
    valid_epss_codes: &HashSet<String>,
) -> SinResult<Vec<BusinessProcessWorkflow>> {
    let path = repo_root.join(PROCESSES_CATALOG_REL);
    let raw = fs::read_to_string(&path).map_err(|_| {
        SinError::NotFound(format!(
            "katalog proses bisnis tidak ditemukan di `{}`",
            path.display()
        ))
    })?;
    let catalog: BusinessProcessCatalog = serde_json::from_str(&raw)?;
    if catalog.workflows.is_empty() {
        return Err(SinError::Validation(
            "katalog proses bisnis tidak boleh kosong".to_string(),
        ));
    }

    for wf in &catalog.workflows {
        if wf.decision_points.is_empty() {
            return Err(SinError::Validation(format!(
                "proses `{}` wajib memiliki minimal 1 decision_point",
                wf.id
            )));
        }
        if wf.known_context_gaps.is_empty() {
            return Err(SinError::Validation(format!(
                "proses `{}` wajib mencantumkan known_context_gaps secara transparan",
                wf.id
            )));
        }
        for code in &wf.linked_epss_codes {
            if !valid_epss_codes.contains(code) {
                return Err(SinError::Validation(format!(
                    "proses `{}` merujuk kode EPSS `{code}` yang tidak ada di katalog OSCAL",
                    wf.id
                )));
            }
        }
    }

    validate_workflow_actors(repo_root, &catalog.workflows)?;
    Ok(catalog.workflows)
}
