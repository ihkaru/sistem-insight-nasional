import type {
  ExternalSignalsHistory,
  MacroTargetTrackerReport,
} from "./growth-live-types";

export * from "./growth-live-types";

export interface GrowthQualityThesis {
  kicker: string;
  title: string;
  summary: string;
  key_principle: string;
}

export interface StructuralRuleCard {
  id: string;
  code: string;
  title: string;
  mechanism: string;
  indonesia_proof: string;
  mempawah_proof: string;
  source: string;
}

export interface FiscalLeakStage {
  id: string;
  stage: string;
  assumption: string;
  reality: string;
  indonesia_evidence: string;
  mempawah_evidence: string;
  severity: string;
  source: string;
}

export interface TransmissionChannelCard {
  id: string;
  name: string;
  speed_badge: string;
  tone: string;
  how_it_works: string;
  why_it_works: string;
  indonesia_status: string;
  mempawah_status: string;
}

export interface GrowthQualityKpi {
  label: string;
  value: string;
  period: string;
  tone: string;
  note: string;
  source: string;
}

export interface GrowthConsumptionPoint {
  period: string;
  gdp_growth_pct: number;
  pkrt_growth_pct: number;
  pkrt_share_pct: number;
}

export interface NationalFiscalSpacePoint {
  year: string;
  tax_ratio_pct: number;
  deficit_pct_gdp: number;
  debt_ratio_pct_gdp: number;
}

export interface NationalFiscalLeakagePoint {
  year: string;
  tax_expenditure_t: number;
  debt_interest_t: number | null;
}

export interface LocalApbdStructurePoint {
  year: string;
  pendapatan_miliar_rp: number;
  pad_share_pct: number;
  tkdd_share_pct: number;
  pegawai_share_pct: number;
  modal_share_pct: number;
}

export interface LaborWelfarePoint {
  year: string;
  informal_pct: number | null;
  poverty_p0_pct: number;
  tpt_pct: number | null;
  gini: number | null;
}

export interface IndonesiaGrowthQuality {
  scope_id: string;
  scope_name: string;
  subtitle: string;
  verdict_status: string;
  verdict_badge: string;
  verdict_title: string;
  verdict_summary: string;
  kpis: GrowthQualityKpi[];
  growth_vs_consumption: GrowthConsumptionPoint[];
  fiscal_space_series: NationalFiscalSpacePoint[];
  fiscal_leakage_triliun: NationalFiscalLeakagePoint[];
  labor_welfare_series: LaborWelfarePoint[];
}

export interface MempawahGrowthQuality {
  scope_id: string;
  scope_name: string;
  subtitle: string;
  verdict_status: string;
  verdict_badge: string;
  verdict_title: string;
  verdict_summary: string;
  kpis: GrowthQualityKpi[];
  growth_vs_consumption: GrowthConsumptionPoint[];
  apbd_structure_series: LocalApbdStructurePoint[];
  labor_welfare_series: LaborWelfarePoint[];
  local_countermeasures: string[];
}

export interface ExternalSignalCard {
  id: string;
  category: string;
  label: string;
  value: string;
  period: string;
  tone: string;
  relevance: string;
  source: string;
}

export interface AseanTaxPeerRow {
  country_iso3: string;
  country_name: string;
  year: string;
  tax_ratio_pct: number;
  gdp_growth_pct: number | null;
  highlight: boolean;
  source_note?: string;
}

export interface ExternalSignalsLive {
  total_external_rows: number;
  fx_monetary_cards: ExternalSignalCard[];
  commodity_cards: ExternalSignalCard[];
  climate_cards: ExternalSignalCard[];
  asean_tax_peers: AseanTaxPeerRow[];
  history?: ExternalSignalsHistory;
}

export interface GrowthQualityReport {
  schema_version: string;
  generated_date: string;
  data_source_mode?: string;
  pg_rows_hydrated?: number;
  core_thesis: GrowthQualityThesis;
  four_structural_rules: StructuralRuleCard[];
  four_fiscal_leaks: FiscalLeakStage[];
  two_channels: TransmissionChannelCard[];
  indonesia: IndonesiaGrowthQuality;
  mempawah: MempawahGrowthQuality;
  external_signals?: ExternalSignalsLive;
  macro_targets_2030?: MacroTargetTrackerReport;
}
