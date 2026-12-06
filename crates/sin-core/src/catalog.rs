use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::calendar::LinkedInsightRef;
use crate::error::{SinError, SinResult};

pub const EDITORIAL_CATALOG_REL: &str = "docs/references/00-index/editorial-catalog.json";

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HomeRoleChartConfig {
    pub chart_id: String,
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub show_in_overview: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FlagshipPortalLink {
    pub url: String,
    pub label: String,
    #[serde(default)]
    pub roadmap_refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EditorialCatalogEntryDoc {
    pub slug: String,
    pub title: String,
    pub short_title: String,
    pub wave: u8,
    pub wave_label: String,
    pub audience: String,
    pub phase_ref: String,
    pub epistemic_mode: String,
    pub deadline_note: String,
    pub summary: String,
    pub relative_path: String,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub is_internal_team: bool,
    #[serde(default)]
    pub chart_ids: Vec<String>,
    #[serde(default)]
    pub calendar_refs: Vec<String>,
    #[serde(default)]
    pub calendar_category_fallbacks: Vec<String>,
    #[serde(default)]
    pub roadmap_refs: Vec<String>,
    #[serde(default)]
    pub roadmap_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EditorialCatalogDocument {
    pub schema_version: String,
    pub last_verified: String,
    pub description: String,
    #[serde(default)]
    pub home_role_charts: Vec<HomeRoleChartConfig>,
    #[serde(default)]
    pub flagship_links: Vec<FlagshipPortalLink>,
    #[serde(default)]
    pub entries: Vec<EditorialCatalogEntryDoc>,
}

pub fn load_editorial_catalog(repo_root: &Path) -> SinResult<EditorialCatalogDocument> {
    let path = repo_root.join(EDITORIAL_CATALOG_REL);
    let raw = std::fs::read_to_string(&path).map_err(|_| {
        SinError::NotFound(format!(
            "katalog editorial tidak ditemukan di `{}`",
            path.display()
        ))
    })?;
    Ok(serde_json::from_str(&raw)?)
}

/// Resolves linked portal articles for a calendar event from the shared editorial catalog SSoT.
pub fn linked_insights_from_catalog(
    catalog: &EditorialCatalogDocument,
    event_id: &str,
    category: &str,
) -> Vec<LinkedInsightRef> {
    let exact: Vec<LinkedInsightRef> = catalog
        .entries
        .iter()
        .filter(|e| e.calendar_refs.iter().any(|id| id == event_id))
        .map(|e| LinkedInsightRef {
            slug: e.slug.clone(),
            label: e.short_title.clone(),
        })
        .collect();
    if !exact.is_empty() {
        return exact;
    }
    catalog
        .entries
        .iter()
        .filter(|e| e.calendar_category_fallbacks.iter().any(|c| c == category))
        .map(|e| LinkedInsightRef {
            slug: e.slug.clone(),
            label: e.short_title.clone(),
        })
        .collect()
}

/// Resolves a related portal link (`/insight/...`, `/deck/...`, `/kalender`) for a roadmap `PH-*` ID.
pub fn related_portal_link_from_catalog(
    catalog: &EditorialCatalogDocument,
    phase_id: &str,
) -> Option<(String, String)> {
    for flag in &catalog.flagship_links {
        if flag.roadmap_refs.iter().any(|r| r == phase_id) {
            return Some((flag.url.clone(), flag.label.clone()));
        }
    }
    for entry in &catalog.entries {
        if entry.roadmap_refs.iter().any(|r| r == phase_id) {
            let label = entry
                .roadmap_label
                .clone()
                .unwrap_or_else(|| entry.short_title.clone());
            return Some((format!("/insight/{}", entry.slug), label));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::portal_roles_catalog;
    use std::collections::HashSet;

    #[test]
    fn editorial_catalog_json_validates_all_files_roles_and_links() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let doc = load_editorial_catalog(root).unwrap();
        assert!(doc.entries.len() >= 22);

        let valid_roles: HashSet<String> = portal_roles_catalog()
            .into_iter()
            .map(|r| r.id)
            .collect();
        let mut slugs = HashSet::new();
        for entry in &doc.entries {
            assert!(slugs.insert(entry.slug.clone()), "duplicate slug: {}", entry.slug);
            assert!(
                root.join(&entry.relative_path).is_file(),
                "missing editorial source file `{}`",
                entry.relative_path
            );
            assert!(!entry.roles.is_empty(), "{} needs >= 1 role", entry.slug);
            for r in &entry.roles {
                assert!(valid_roles.contains(r), "{} has unknown role `{r}`", entry.slug);
            }
        }
        assert!(related_portal_link_from_catalog(&doc, "PH-0019V").is_some());
        assert!(related_portal_link_from_catalog(&doc, "PH-0073").is_some());
        assert!(!linked_insights_from_catalog(&doc, "CAL-RKPDES-USULAN-KE-KABUPATEN", "siklus-daerah").is_empty());
    }
}
