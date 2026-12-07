export interface CalmTimelineMomentView {
  id: string;
  name: string;
  description: string;
  valid_from: string | null;
  target_model_key: string | null;
  adrs: string[];
  is_current: boolean;
}

export interface CalmNodeView {
  id: string;
  node_type: string;
  name: string;
  description: string;
  drill_down_key: string | null;
  protocols: string[];
}

export interface CalmRelationshipView {
  id: string;
  kind: string;
  source_id: string;
  source_label: string;
  target_ids: string[];
  target_labels: string[];
  description: string;
  protocol: string | null;
}

export interface CalmFlowStepView {
  sequence: number;
  relationship_id: string;
  description: string;
}

export interface CalmFlowView {
  id: string;
  name: string;
  description: string;
  svg_url: string | null;
  steps: CalmFlowStepView[];
}

export interface CalmControlView {
  id: string;
  description: string;
  enforcement_status: string;
  legal_basis: string;
  principles: string[];
}

export interface CalmModelView {
  model_key: string;
  tab_label: string;
  unique_id: string;
  name: string;
  description: string;
  schema_url: string;
  layer: string;
  version: string;
  verified_date: string | null;
  implementation_status: string | null;
  cognitive_budget_max_nodes: number | null;
  source_json_path: string;
  overview_svg_url: string | null;
  generated_svg_count: number;
  adrs: string[];
  nodes: CalmNodeView[];
  relationships: CalmRelationshipView[];
  flows: CalmFlowView[];
  controls: CalmControlView[];
}

export interface CalmPortalReport {
  schema_version: string;
  cli_package: string;
  total_models: number;
  total_generated_svgs: number;
  current_moment: string;
  timeline_moments: CalmTimelineMomentView[];
  models: CalmModelView[];
}
