export interface BpsSeries {
  id: string;
  varId: number;
  title: string;
  unit: string | null;
  decimals: number;
  subject: string;
  lastUpdate: string | null;
  /** Row dimension: kab/kota for peer tables, or a category such as employment status. */
  rowLabels: Record<string, string>;
  /** values[row][year] */
  values: Record<string, Record<string, number>>;
}

export interface CkanResource {
  name: string;
  format: string;
  lastModified: string | null;
  /** Parsed rows. Present only for datasets chosen for analysis. */
  rows?: Record<string, string>[];
}

export interface CkanDataset {
  slug: string;
  title: string;
  organization: string;
  modified: string | null;
  resources: CkanResource[];
}

export interface Snapshot {
  schema_version: string;
  retrieved: string;
  reference_year: number;
  sources: { bps: string; ckan: string };
  bps: BpsSeries[];
  ckan: CkanDataset[];
}
