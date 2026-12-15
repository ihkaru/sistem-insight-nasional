export interface MacroTargetPoint {
  year: string;
  actual: number | null;
  target: number | null;
  target_low?: number | null;
  target_high?: number | null;
}

export interface MacroTargetIndicator {
  id: string;
  name: string;
  short_name: string;
  unit: string;
  decimals: number;
  direction: "higher" | "lower" | string;
  latest_period: string;
  latest_actual: number;
  target_2026_label: string;
  target_2030_label: string;
  status: "melampaui_2030" | "di_atas_target" | "perlu_percepatan" | string;
  status_label: string;
  tone: "ok" | "warn" | "neutral" | string;
  gap_summary: string;
  policy_note: string;
  source_actual: string;
  source_target: string;
  provisional_note?: string;
  points: MacroTargetPoint[];
}

export interface MacroTargetTrackerReport {
  ref_area_code: string;
  ref_area_name: string;
  data_source_mode: string;
  horizon_label: string;
  source_target: string;
  source_actual: string;
  count_melampaui_2030: number;
  count_di_atas_target: number;
  count_perlu_percepatan: number;
  indicators: MacroTargetIndicator[];
}

export interface FxMonetaryHistory {
  fx_labels: string[];
  usdidr_monthly: (number | null)[];
  sgdidr_monthly: (number | null)[];
  mon_labels: string[];
  bi_rate_monthly: (number | null)[];
  reer_monthly: (number | null)[];
}

export interface CommoditiesHistory {
  labels: string[];
  palm_oil: (number | null)[];
  aluminum: (number | null)[];
  brent: (number | null)[];
  rice: (number | null)[];
  urea: (number | null)[];
  rubber: (number | null)[];
}

export interface ClimateHistory {
  enso_labels: string[];
  enso_oni: (number | null)[];
  rain_labels: string[];
  mempawah_rain_mm: (number | null)[];
  mempawah_temp_max_c: (number | null)[];
}

export interface AseanCountrySeries {
  country_iso3: string;
  country_name: string;
  highlight: boolean;
  values: (number | null)[];
}

export interface AseanMultiYearHistory {
  years: string[];
  gdp_growth: AseanCountrySeries[];
  gdp_per_capita_ppp: AseanCountrySeries[];
  inflation_cpi: AseanCountrySeries[];
  unemployment: AseanCountrySeries[];
}

export interface ExternalSignalsHistory {
  fx_monetary: FxMonetaryHistory;
  commodities: CommoditiesHistory;
  climate: ClimateHistory;
  asean: AseanMultiYearHistory;
}
