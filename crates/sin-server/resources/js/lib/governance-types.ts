export interface GovernanceDomainSummary {
  id: string;
  title: string;
  weight_pct: number;
  baseline_index_2026: number;
  indicator_count: number;
  penyelenggara_count: number;
  kegiatan_count: number;
  gap_count: number;
}

export interface GovernanceBudgetGate {
  gate_id: string;
  label: string;
  legal_basis: string;
  lead_actor: string;
  mapped_indicator_count: number;
  gap_indicator_codes: string[];
  summary: string;
}

export interface GovernanceControlRow {
  code: string;
  domain_id: string;
  domain_title: string;
  aspect: string;
  title: string;
  assessment_object: "penyelenggara" | "kegiatan_statistik" | string;
  ips_weight_pct: number;
  baseline_score_2026: number;
  is_gap_below_l3: boolean;
  uu28_articles: string;
  ewalidata_coverage: "tertutup_penuh" | "parsial" | "belum_tertutup" | string;
  ewalidata_scope_note: string;
  budget_gates: string[];
  lead_role: string;
  support_roles: string;
  shared_evidence: string;
  guidance: string;
}

export interface OpdBudgetGateEvaluation {
  short_name: string;
  pembinaan_role: string;
  lk01_filled: boolean;
  dssd_fill_pct: number;
  ckan_datasets: number;
  ckan_xls_legacy_count: number;
  renja_gate_status: string;
  rka_gate_status: string;
  lppd_gate_status: string;
  priority_actions: string[];
}

export interface BusinessProcessDecisionPoint {
  id: string;
  title: string;
  window: string;
  forum: string;
  decision_owner_entity_id: string;
  supporting_entity_ids: string[];
  actionable_levers: string[];
  required_evidence: string[];
}

export interface BusinessProcessWorkflow {
  id: string;
  title: string;
  category: string;
  cycle: string;
  upstream_inputs: string[];
  decision_points: BusinessProcessDecisionPoint[];
  legal_basis: string[];
  linked_epss_codes: string[];
  linked_routes: string[];
  known_context_gaps: string[];
}

export interface EpssGovernanceReport {
  oscal_version: string;
  catalog_title: string;
  official_letter: string;
  official_letter_date: string;
  baseline_ips_2026: number;
  baseline_predicate_2026: string;
  uu28_effective_date: string;
  uu28_transition_deadline: string;
  total_controls: number;
  penyelenggara_count: number;
  kegiatan_count: number;
  gap_count: number;
  ewalidata_full_count: number;
  ewalidata_partial_count: number;
  ewalidata_none_count: number;
  domains: GovernanceDomainSummary[];
  budget_gates: GovernanceBudgetGate[];
  controls: GovernanceControlRow[];
  opd_evaluations: OpdBudgetGateEvaluation[];
  business_processes: BusinessProcessWorkflow[];
}
