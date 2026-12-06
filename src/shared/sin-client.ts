import { spawnSync } from "node:child_process";

/**
 * Shared read-only transport adapter to the live `sin` CLI (`https://sin.dvlpid.my.id`).
 * Supports dependency injection (`SinRunner`) so every VSA slice remains 100% hermetic in `bun test`.
 */
export type SinRunner = (args: string[]) => unknown;

export interface SinObservationRow {
  obs_id: string;
  indicator_id: string;
  indicator_name: string;
  ref_area_code: string;
  time_period: string;
  obs_value: number | null;
  obs_value_text: string | null;
  unit: string;
  dimensions?: Record<string, unknown>;
  attributes?: {
    facets?: Record<string, string>;
    data_quality_flags?: string[];
    verification?: string;
    [key: string]: unknown;
  };
}

export interface SinQueryResponse {
  count?: number;
  observations?: SinObservationRow[];
  data?: SinObservationRow[];
}

export interface SinAnomalySummary {
  total_flagged_rows: number;
  total_flagged_indicators: number;
  by_flag: Array<{ flag: string; rows: number; indicators: number }>;
  rows: Array<{
    obs_id: string;
    indicator_id: string;
    indicator_name: string;
    ref_area_code: string;
    time_period: string;
    obs_value: number | null;
    unit: string;
    flags: string[];
    source_system: string;
  }>;
}

export function extractRows(resp: SinQueryResponse): SinObservationRow[] {
  return resp.observations ?? resp.data ?? [];
}

/** Default live runner invoking `/usr/local/bin/sin` (or PATH `sin`) with `--json`. */
export const defaultSinRunner: SinRunner = (args: string[]): unknown => {
  const res = spawnSync("sin", args, {
    encoding: "utf-8",
    maxBuffer: 20 * 1024 * 1024,
  });
  if (res.error) {
    throw new Error(`Failed to invoke sin CLI: ${res.error.message}`);
  }
  const stdout = (res.stdout ?? "").trim();
  if (!stdout) {
    throw new Error(`sin ${args.join(" ")} returned empty output (exit=${res.status}): ${res.stderr}`);
  }
  // Handle rare trailing error JSON when strict mode exits non-zero
  try {
    return JSON.parse(stdout);
  } catch {
    const firstObjEnd = stdout.indexOf("\n{");
    if (firstObjEnd > 0) {
      return JSON.parse(stdout.slice(0, firstObjEnd));
    }
    throw new Error(`Failed to parse JSON from sin ${args.join(" ")}: ${stdout.slice(0, 200)}`);
  }
};
