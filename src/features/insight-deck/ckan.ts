import { type RetryDeps, fetchWithRetry } from "../../shared/http.ts";
import { ANALYSED_DATASETS, CKAN_BASE, LOKUS_ORGS } from "./sources.ts";
import type { CkanDataset, CkanResource } from "./types.ts";

interface PackageResult {
  name: string;
  title: string;
  metadata_modified?: string;
  resources?: { name: string; format: string; url: string; last_modified?: string }[];
}

/** Parse delimiter-separated text. The delimiter is the more frequent of `;` and `,` in the header. Empty rows are dropped. */
export function parseCsv(text: string): Record<string, string>[] {
  const lines = text.replace(/^\uFEFF/, "").split(/\r?\n/).filter((l) => l.trim().length > 0);
  if (!lines.length) return [];
  const head = lines[0]!;
  const delim = head.split(";").length >= head.split(",").length ? ";" : ",";
  const keys = head.split(delim).map((k) => k.trim());
  const rows: Record<string, string>[] = [];
  for (const line of lines.slice(1)) {
    const cells = line.split(delim).map((c) => c.trim());
    if (cells.every((c) => c === "")) continue;
    rows.push(Object.fromEntries(keys.map((k, i) => [k, cells[i] ?? ""])));
  }
  return rows;
}

async function getJson<T>(path: string, deps: RetryDeps): Promise<T> {
  const res = await fetchWithRetry(`${CKAN_BASE}/${path}`, `CKAN ${path.split("?")[0]}`, deps);
  if (!res.ok) throw new Error(`CKAN responded ${res.status} (${path})`);
  const body = (await res.json()) as { success: boolean; result: T };
  if (!body.success) throw new Error(`CKAN reported failure (${path})`);
  return body.result;
}

const toResource = (r: NonNullable<PackageResult["resources"]>[number]): CkanResource => ({
  name: r.name,
  format: r.format,
  lastModified: r.last_modified?.slice(0, 10) ?? null,
});

async function withRows(p: PackageResult, deps: RetryDeps): Promise<CkanResource[]> {
  const out: CkanResource[] = [];
  for (const r of p.resources ?? []) {
    const resource = toResource(r);
    if (r.format.toLowerCase() === "csv") {
      const res = await fetchWithRetry(r.url, `CKAN resource ${r.name}`, deps);
      if (!res.ok) throw new Error(`CKAN resource ${r.name} responded ${res.status}`);
      resource.rows = parseCsv(await res.text());
    }
    out.push(resource);
  }
  return out;
}

/** Metadata for every dataset of the priority OPDs, plus rows for the datasets chosen for analysis. */
export async function fetchLokusDatasets(deps: RetryDeps = {}): Promise<CkanDataset[]> {
  const out: CkanDataset[] = [];
  for (const org of LOKUS_ORGS) {
    const found = await getJson<{ results: PackageResult[] }>(`package_search?fq=organization:${org.slug}&rows=100`, deps);
    const sorted = [...found.results].sort((a, b) => a.name.localeCompare(b.name));
    for (const p of sorted) {
      const analysed = ANALYSED_DATASETS.includes(p.name);
      const resources = analysed ? await withRows(p, deps) : (p.resources ?? []).map(toResource);
      out.push({ slug: p.name, title: p.title, organization: org.short, modified: p.metadata_modified?.slice(0, 10) ?? null, resources });
    }
  }
  return out;
}
