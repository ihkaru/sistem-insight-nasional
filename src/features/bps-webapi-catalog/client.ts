export const BPS_BASE = "https://webapi.bps.go.id/v1/api";
const CONCURRENCY = 2;
const MAX_ATTEMPTS = 6;

export type Model = "var" | "statictable" | "subject";
type FetchFn = (url: string) => Promise<Response>;
export interface Deps {
  fetchFn?: FetchFn;
  sleep?: (ms: number) => Promise<void>;
}

const defaultFetch: FetchFn = (u) => fetch(u, { signal: AbortSignal.timeout(60_000) });
const defaultSleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** Back off on throttling (429) and transient 5xx, honouring Retry-After when the server sends it. */
export function retryDelayMs(status: number, attempt: number, retryAfter: string | null): number | null {
  if (status !== 429 && status < 500) return null;
  if (attempt >= MAX_ATTEMPTS) return null;
  const seconds = Number(retryAfter);
  return Number.isFinite(seconds) && seconds > 0 ? seconds * 1000 : 1500 * 2 ** (attempt - 1);
}

interface Envelope {
  status?: string;
  "data-availability"?: string;
  data?: [{ page: number; pages: number; total: number }, ...unknown[]] | unknown[];
}

/** Remove the key from any text before it can reach a log, error, or file. */
export function redact(text: string, key: string): string {
  return key ? text.split(key).join("<key>") : text;
}

async function getPage(model: Model, domain: string, page: number, key: string, deps: Deps): Promise<{ pages: number; items: unknown[] }> {
  const fetchFn = deps.fetchFn ?? defaultFetch;
  const sleep = deps.sleep ?? defaultSleep;
  const url = `${BPS_BASE}/list/model/${model}/domain/${domain}/page/${page}/key/${key}/`;
  let res!: Response;
  for (let attempt = 1; ; attempt++) {
    try {
      res = await fetchFn(url);
    } catch (err) {
      throw new Error(redact(`BPS WebAPI request failed (${model} ${domain} p${page}): ${String(err)}`, key));
    }
    const wait = res.ok ? null : retryDelayMs(res.status, attempt, res.headers.get("retry-after"));
    if (wait === null) break;
    await sleep(wait);
  }
  if (!res.ok) throw new Error(`BPS WebAPI responded ${res.status} (${model} ${domain} p${page})`);
  const body = (await res.json()) as Envelope;
  if (body["data-availability"] !== "available" || !Array.isArray(body.data) || body.data.length < 2) return { pages: 0, items: [] };
  const meta = body.data[0] as { pages: number };
  return { pages: meta.pages, items: body.data[1] as unknown[] };
}

/** Fetch every page of a list model for one domain, keeping page order deterministic. */
export async function fetchAll(
  model: Model,
  domain: string,
  key: string,
  deps: Deps = {},
): Promise<unknown[]> {
  const first = await getPage(model, domain, 1, key, deps);
  const pages = new Map<number, unknown[]>([[1, first.items]]);
  const rest = Array.from({ length: Math.max(0, first.pages - 1) }, (_, i) => i + 2);
  for (let i = 0; i < rest.length; i += CONCURRENCY) {
    const chunk = rest.slice(i, i + CONCURRENCY);
    const got = await Promise.all(chunk.map((p) => getPage(model, domain, p, key, deps)));
    chunk.forEach((p, j) => pages.set(p, got[j]!.items));
  }
  return [...pages.keys()].sort((a, b) => a - b).flatMap((p) => pages.get(p)!);
}
