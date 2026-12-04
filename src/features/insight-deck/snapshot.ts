import { redact } from "../../shared/http.ts";
import { type RetryDeps } from "../../shared/http.ts";
import { fetchBpsSeries } from "./bps.ts";
import { fetchLokusDatasets } from "./ckan.ts";
import { BPS_SPECS } from "./sources.ts";
import type { Snapshot } from "./types.ts";

/** Throw if the serialized snapshot contains the API key. Last line of defense before writing to disk. */
export function assertNoKey(serialized: string, key: string): void {
  if (key && serialized.includes(key)) throw new Error("API key found in snapshot output, refusing to write");
}

export async function buildSnapshot(key: string, retrieved: string, deps: RetryDeps = {}): Promise<Snapshot> {
  const bps = [];
  for (const spec of BPS_SPECS) bps.push(await fetchBpsSeries(spec, key, deps));
  const ckan = await fetchLokusDatasets(deps);
  const snapshot: Snapshot = {
    schema_version: "1.0.0",
    retrieved,
    reference_year: Number(retrieved.slice(0, 4)),
    sources: { bps: "webapi.bps.go.id /list/model/data (domain 6104)", ckan: "satudata.mempawahkab.go.id CKAN API (package_search, package_show, resource CSV)" },
    bps,
    ckan,
  };
  assertNoKey(JSON.stringify(snapshot), key);
  return snapshot;
}

export { redact };
