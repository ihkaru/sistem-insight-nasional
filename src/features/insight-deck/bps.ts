import { type RetryDeps, fetchWithRetry, redact } from "../../shared/http.ts";
import { BPS_DOMAIN, FIRST_YEAR, LAST_YEAR, type BpsSpec } from "./sources.ts";
import type { BpsSeries } from "./types.ts";

const BASE = "https://webapi.bps.go.id/v1/api/list/model/data/lang/ind";
const MAX_YEARS_PER_REQUEST = 3;

interface Labeled {
  val: string | number;
  label: string;
}

interface DataResponse {
  "data-availability"?: string;
  last_update?: string;
  subject?: Labeled[];
  var?: { label: string; unit?: string | null; decimal?: number }[];
  vervar?: Labeled[];
  tahun?: Labeled[];
  turtahun?: Labeled[];
  datacontent?: Record<string, number | string> | unknown[];
}

const stripTags = (s: string): string => s.replace(/<[^>]*>/g, "").trim();

/** Year windows the API accepts: at most three years per request, as `th` codes (year minus 1900). */
export function yearWindows(first = FIRST_YEAR, last = LAST_YEAR): string[] {
  const out: string[] = [];
  for (let y = first; y <= last; y += MAX_YEARS_PER_REQUEST) {
    out.push(`${y - 1900}:${Math.min(y + MAX_YEARS_PER_REQUEST - 1, last) - 1900}`);
  }
  return out;
}

/** Cell key in `datacontent`: row + variable + turvar + year code + turtahun, concatenated without separators. */
export const cellKey = (row: string | number, varId: number, turvar: string, yearCode: string | number, turtahun: string | number): string =>
  `${row}${varId}${turvar}${yearCode}${turtahun}`;

/** Fold one API response into the series. Missing cells are skipped, never zero-filled. */
export function mergeResponse(series: BpsSeries, spec: BpsSpec, body: DataResponse): void {
  const content = body.datacontent;
  if (body["data-availability"] !== "available" || !content || Array.isArray(content)) return;
  const turtahun = body.turtahun?.[0]?.val ?? 95;
  series.title ||= body.var?.[0]?.label ?? "";
  series.unit ??= body.var?.[0]?.unit ?? null;
  series.decimals = body.var?.[0]?.decimal ?? series.decimals;
  series.subject ||= body.subject?.[0]?.label ?? "";
  series.lastUpdate = body.last_update ?? series.lastUpdate;
  for (const row of body.vervar ?? []) {
    const id = String(row.val);
    series.rowLabels[id] = stripTags(row.label);
    for (const year of body.tahun ?? []) {
      const value = content[cellKey(id, spec.varId, spec.turvar, year.val, turtahun)];
      if (typeof value === "number") (series.values[id] ??= {})[year.label] = value;
    }
  }
}

export async function fetchBpsSeries(spec: BpsSpec, key: string, deps: RetryDeps = {}): Promise<BpsSeries> {
  const series: BpsSeries = { id: spec.id, varId: spec.varId, title: "", unit: null, decimals: 2, subject: "", lastUpdate: null, rowLabels: {}, values: {} };
  for (const th of yearWindows()) {
    const url = `${BASE}/domain/${BPS_DOMAIN}/var/${spec.varId}/th/${th}/key/${key}/`;
    const res = await fetchWithRetry(url, `BPS WebAPI var ${spec.varId} th ${th}`, deps, key);
    if (!res.ok) throw new Error(redact(`BPS WebAPI responded ${res.status} (var ${spec.varId} th ${th})`, key));
    mergeResponse(series, spec, (await res.json()) as DataResponse);
  }
  return series;
}
