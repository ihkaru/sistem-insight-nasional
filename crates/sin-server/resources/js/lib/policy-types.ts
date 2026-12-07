export interface ExecutiveBluf {
  kicker: string;
  headline: string;
  summary: string;
  core_paradox: string;
  framework_note: string;
}

export interface PolicyRoleFilter {
  id: string;
  label: string;
  focus: string;
}

export interface HumanSignalCard {
  id: string;
  plain_headline: string;
  figure: string;
  technical_basis: string;
  linked_policy_id: string;
  source_citation: string;
}

export interface EvidenceChartLink {
  chart_number: number;
  label: string;
  topic: string;
}

export interface TheoryOfChangeChain {
  action_input: string;
  immediate_output: string;
  citizen_outcome: string;
}

export interface PolicyPrescription {
  id: string;
  priority_rank: number;
  urgency_label: string;
  title: string;
  plain_problem: string;
  root_cause: string;
  lead_opd: string;
  partner_opds: string[];
  role_groups: string[];
  fiscal_intensity: string;
  quick_wins_90d: string[];
  structural_12m: string[];
  theory_of_change: TheoryOfChangeChain;
  success_metric: string;
  honesty_guardrail: string;
  evidence_charts: EvidenceChartLink[];
  source_citation: string;
}

export interface PlainGlossaryItem {
  term: string;
  plain_meaning: string;
  mempawah_example: string;
}

export interface PolicyDeckSlide {
  id: string;
  section: string;
  kicker: string;
  title: string;
  big_number: string;
  big_number_label: string;
  takeaway: string;
  bullets: string[];
  owner_line: string;
  source_citation: string;
  speaker_notes: string[];
  duration_min: number;
}

export interface PolicyBriefReport {
  generated_date: string;
  ref_area_name: string;
  executive_bluf: ExecutiveBluf;
  decision_roles: PolicyRoleFilter[];
  headline_signals: HumanSignalCard[];
  prescriptions: PolicyPrescription[];
  fiscal_reality_note: string;
  plain_glossary: PlainGlossaryItem[];
  slides: PolicyDeckSlide[];
}
