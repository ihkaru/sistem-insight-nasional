/** Whitelist projections. Anything not listed (notably signed download URLs) is dropped. */
const pick = (raw: any, keys: string[]): Record<string, unknown> => Object.fromEntries(keys.map((k) => [k, raw?.[k] ?? null]));

export const projectVar = (r: any) =>
  pick(r, ["var_id", "title", "sub_id", "sub_name", "subcsa_id", "subcsa_name", "vertical", "unit", "graph_name"]);
export const projectStatic = (r: any) => pick(r, ["table_id", "title", "subj_id", "subj", "updt_date", "size"]);
export const projectSubject = (r: any) => pick(r, ["sub_id", "title", "subcat_id", "subcat", "ntabel"]);

export const byId = (idKey: string) => (a: any, b: any) => Number(a[idKey]) - Number(b[idKey]);

export interface Catalog {
  source: string;
  domain: string;
  retrieved: string;
  counts: { var: number; statictable: number; subject: number };
  var: Record<string, unknown>[];
  statictable: Record<string, unknown>[];
  subject: Record<string, unknown>[];
}

export function buildCatalog(domain: string, retrieved: string, v: unknown[], s: unknown[], sub: unknown[]): Catalog {
  const vars = v.map(projectVar).sort(byId("var_id"));
  const tables = s.map(projectStatic).sort(byId("table_id"));
  const subjects = sub.map(projectSubject).sort(byId("sub_id"));
  return {
    source: "webapi.bps.go.id /list/model/{var,statictable,subject}",
    domain,
    retrieved,
    counts: { var: vars.length, statictable: tables.length, subject: subjects.length },
    var: vars,
    statictable: tables,
    subject: subjects,
  };
}

/** Throw if the serialized catalog contains the API key. Last line of defense before writing to disk. */
export function assertNoKey(serialized: string, key: string): void {
  if (key && serialized.includes(key)) throw new Error("API key found in catalog output, refusing to write");
}
