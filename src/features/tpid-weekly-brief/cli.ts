import { DEFAULT_ACUAN_PATH, loadAcuan } from "./acuan";
import { evaluate } from "./evaluate";
import { renderBrief } from "./render";
import { fetchHargaHarian, toPriceRow } from "./sp2kp";
import type { PriceRow } from "./types";

function arg(name: string, fallback: string): string {
  const i = process.argv.indexOf(`--${name}`);
  return i >= 0 && process.argv[i + 1] ? process.argv[i + 1]! : fallback;
}

function shift(date: string, days: number): string {
  return new Date(Date.parse(date) + days * 86_400_000).toISOString().slice(0, 10);
}

async function main(): Promise<void> {
  const asOf = arg("date", new Date().toISOString().slice(0, 10));
  const pasarId = Number(arg("pasar", "517"));
  const windowDays = Number(arg("window", "14"));
  const fixture = arg("fixture", "");
  const rows: PriceRow[] = fixture
    ? ((await Bun.file(fixture).json()) as { data: unknown[] }).data.flatMap((r) => toPriceRow(r) ?? [])
    : await fetchHargaHarian(pasarId, shift(asOf, -windowDays), asOf);
  const acuan = await loadAcuan(arg("acuan", DEFAULT_ACUAN_PATH));
  const brief = renderBrief(evaluate(rows, acuan, asOf), { asOf, windowDays, pasarId, pasarNama: arg("nama", "Pasar Sebukit Rama Mempawah") });
  const out = arg("out", "");
  if (out) await Bun.write(out, brief);
  else process.stdout.write(brief);
}

if (import.meta.main) await main();
