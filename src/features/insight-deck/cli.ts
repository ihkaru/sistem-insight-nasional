import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { parseRpjmd } from "../../shared/rpjmd.ts";
import { buildDeckModel, type EpssFacts } from "./analyze/model.ts";
import { assertNoKey, buildSnapshot } from "./snapshot.ts";
import type { Snapshot } from "./types.ts";

export const SNAPSHOT_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/snapshot-makro-sektoral.json";

export const MODEL_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/deck-model.json";
const EPSS_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/snapshot-data/epss-hasil-praktisi.json";
const RPJMD_REL = "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/rpjmd-2025-2029-target-indikator-kem-ppkf.md";

const root = process.cwd();
const read = (rel: string) => readFileSync(join(root, rel), "utf-8");

/** Deterministic: the same snapshot, RPJMD table, and EPSS facts always give the same model text. */
export function renderModelText(): string {
  const snapshot = JSON.parse(read(SNAPSHOT_REL)) as Snapshot;
  const epss = JSON.parse(read(EPSS_REL)) as EpssFacts;
  const model = buildDeckModel(snapshot, parseRpjmd(read(RPJMD_REL)), epss);
  return `${JSON.stringify(model, null, 2)}\n`;
}

function writeModel(): number {
  writeFileSync(join(root, MODEL_REL), renderModelText());
  console.log("deck-model: ditulis");
  return 0;
}

function checkModel(): number {
  const current = read(MODEL_REL);
  if (current !== renderModelText()) {
    console.error("deck-model basi terhadap snapshot, tabel RPJMD, atau fakta EPSS (jalankan bun run deck:model)");
    return 1;
  }
  console.log("deck-model: OK");
  return 0;
}


async function fetchSnapshot(): Promise<number> {
  const key = process.env.BPS_WEBAPI_KEY ?? "";
  if (!key) {
    console.error("BPS_WEBAPI_KEY belum ada di environment. Jalankan lewat secret manager.");
    return 2;
  }
  const retrieved = new Date().toLocaleDateString("sv-SE");
  const snapshot = await buildSnapshot(key, retrieved);
  const text = `${JSON.stringify(snapshot, null, 2)}\n`;
  assertNoKey(text, key);
  const path = join(root, SNAPSHOT_REL);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
  console.log(`snapshot: ${snapshot.bps.length} seri BPS, ${snapshot.ckan.length} dataset CKAN, tanggal ambil ${retrieved}`);
  return 0;
}

if (import.meta.main) {
  const cmd = process.argv[2];
  if (cmd === "fetch") process.exit(await fetchSnapshot());
  if (cmd === "model") process.exit(writeModel());
  if (cmd === "check") process.exit(checkModel());
  console.error("usage: bun run src/features/insight-deck/cli.ts <fetch|model|check>");
  process.exit(2);
}
