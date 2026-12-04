export const MAX_ATTEMPTS = 6;

/** Back off on throttling (429) and transient 5xx, honouring Retry-After when the server sends it. */
export function retryDelayMs(status: number, attempt: number, retryAfter: string | null): number | null {
  if (status !== 429 && status < 500) return null;
  if (attempt >= MAX_ATTEMPTS) return null;
  const seconds = Number(retryAfter);
  return Number.isFinite(seconds) && seconds > 0 ? seconds * 1000 : 1500 * 2 ** (attempt - 1);
}

/** Remove the key from any text before it can reach a log, error, or file. */
export function redact(text: string, key: string): string {
  return key ? text.split(key).join("<key>") : text;
}


type FetchFn = (url: string) => Promise<Response>;

export interface RetryDeps {
  fetchFn?: FetchFn;
  sleep?: (ms: number) => Promise<void>;
}

const defaultFetch: FetchFn = (u) => fetch(u, { signal: AbortSignal.timeout(60_000) });
const defaultSleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** GET with backoff on 429 and 5xx. Errors never include the secret: pass it as `secret` so it is redacted. */
export async function fetchWithRetry(url: string, label: string, deps: RetryDeps = {}, secret = ""): Promise<Response> {
  const fetchFn = deps.fetchFn ?? defaultFetch;
  const sleep = deps.sleep ?? defaultSleep;
  let res!: Response;
  for (let attempt = 1; ; attempt++) {
    try {
      res = await fetchFn(url);
    } catch (err) {
      throw new Error(redact(`${label} request failed: ${String(err)}`, secret));
    }
    const wait = res.ok ? null : retryDelayMs(res.status, attempt, res.headers.get("retry-after"));
    if (wait === null) break;
    await sleep(wait);
  }
  return res;
}
