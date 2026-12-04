import type { CkanDataset } from "../types.ts";

export interface OpdFreshness {
  organization: string;
  datasets: number;
  /** Latest year found in any resource name per dataset, null when no resource name carries a year. */
  latestYears: (number | null)[];
  newestYear: number | null;
  lagYears: number | null;
  staleDatasets: number;
  titleYearMismatch: number;
  modifiedRange: { from: string; to: string } | null;
}

const YEAR = /20\d\d/g;
const STALE_AFTER_YEARS = 2;
const MODIFIED_BATCH_DAYS = 7;

const yearsIn = (text: string): number[] => (text.match(YEAR) ?? []).map(Number);

export function latestYear(ds: CkanDataset): number | null {
  const years = ds.resources.flatMap((r) => yearsIn(r.name));
  return years.length ? Math.max(...years) : null;
}

/** Year written in the dataset slug, which is what the portal shows in the URL and title. */
export function slugYear(ds: CkanDataset): number | null {
  const y = yearsIn(ds.slug);
  return y.length ? y[y.length - 1]! : null;
}

export function opdFreshness(datasets: CkanDataset[], organization: string, referenceYear: number): OpdFreshness {
  const own = datasets.filter((d) => d.organization === organization);
  const latest = own.map(latestYear);
  const known = latest.filter((y): y is number => y !== null);
  const newest = known.length ? Math.max(...known) : null;
  const dates = own.map((d) => d.modified).filter((d): d is string => !!d).sort();
  return {
    organization,
    datasets: own.length,
    latestYears: latest,
    newestYear: newest,
    lagYears: newest === null ? null : referenceYear - newest,
    staleDatasets: known.filter((y) => referenceYear - y > STALE_AFTER_YEARS).length,
    titleYearMismatch: own.filter((d) => {
      const s = slugYear(d);
      const l = latestYear(d);
      return s !== null && l !== null && s !== l;
    }).length,
    modifiedRange: dates.length ? { from: dates[0]!, to: dates[dates.length - 1]! } : null,
  };
}

/** True when every dataset was last modified within a few days: the date then reflects a bulk upload, not data currency. */
export function modifiedIsBatch(f: OpdFreshness): boolean {
  if (!f.modifiedRange) return false;
  const days = (Date.parse(f.modifiedRange.to) - Date.parse(f.modifiedRange.from)) / 86_400_000;
  return days <= MODIFIED_BATCH_DAYS;
}
