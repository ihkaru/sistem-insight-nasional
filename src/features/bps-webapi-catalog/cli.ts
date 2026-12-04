import { fetchAll } from "./client";
import { assertNoKey, buildCatalog } from "./project";

const OUT_DIR = "docs/references/05-standar-teknis-interoperabilitas";

function arg(name: string, fallback: string): string {
  const i = process.argv.indexOf(`--${name}`);
  return i >= 0 && process.argv[i + 1] ? process.argv[i + 1]! : fallback;
}

async function main(): Promise<void> {
  const key = process.env.BPS_WEBAPI_KEY;
  if (!key) throw new Error("BPS_WEBAPI_KEY is not set. Run through the secret manager, never pass the key on the command line.");
  const retrieved = arg("date", new Date().toISOString().slice(0, 10));
  for (const domain of arg("domains", "6104,6100").split(",")) {
    const [v, s, sub] = [await fetchAll("var", domain, key), await fetchAll("statictable", domain, key), await fetchAll("subject", domain, key)];
    const catalog = buildCatalog(domain, retrieved, v, s, sub);
    const text = `${JSON.stringify(catalog, null, 2)}\n`;
    assertNoKey(text, key);
    await Bun.write(`${OUT_DIR}/webapi-bps-katalog-${domain}.json`, text);
    console.log(`domain ${domain}: ${catalog.counts.var} variabel, ${catalog.counts.statictable} tabel statis, ${catalog.counts.subject} subjek`);
  }
}

if (import.meta.main) await main();
