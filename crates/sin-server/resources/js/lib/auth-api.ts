let cachedCsrf = "";

export function setCsrfToken(token: string | null | undefined): void {
  cachedCsrf = (token ?? "").trim();
}

export function readCsrfCookie(): string {
  if (typeof document !== "undefined") {
    const m = document.cookie.match(/(?:^|;\s*)sin_csrf=([^;]+)/);
    if (m && m[1]) return decodeURIComponent(m[1]);
  }
  return cachedCsrf;
}

export async function authFetch<T>(
  url: string,
  options: RequestInit = {},
  adminEnvKey = ""
): Promise<{ ok: boolean; status: number; data: T | null; error: string | null }> {
  const method = (options.method ?? "GET").toUpperCase();
  const headers = new Headers(options.headers ?? {});
  if (options.body && !headers.has("content-type")) {
    headers.set("content-type", "application/json");
  }
  if (!["GET", "HEAD", "OPTIONS"].includes(method)) {
    const csrf = readCsrfCookie();
    if (csrf) headers.set("X-SIN-CSRF", csrf);
  }
  if (adminEnvKey.trim()) {
    headers.set("X-API-Key", adminEnvKey.trim());
  }
  try {
    const res = await fetch(url, { ...options, headers, credentials: "same-origin" });
    const text = await res.text();
    const parsed = text ? JSON.parse(text) : null;
    if (parsed && typeof parsed.csrf_token === "string") {
      setCsrfToken(parsed.csrf_token);
    }
    if (!res.ok) {
      const msg = parsed?.detail || parsed?.message || `Permintaan gagal (HTTP ${res.status})`;
      return { ok: false, status: res.status, data: parsed as T, error: String(msg) };
    }
    return { ok: true, status: res.status, data: parsed as T, error: null };
  } catch (err) {
    return {
      ok: false,
      status: 0,
      data: null,
      error: err instanceof Error ? err.message : "Gagal menghubungi server.",
    };
  }
}

export function formatShortTime(iso: string | null | undefined): string {
  if (!iso) return "–";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleString("id-ID", {
    day: "2-digit",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function statusTone(status: string): "ok" | "warn" | "err" | "neutral" {
  if (["active", "resolved", "success"].includes(status)) return "ok";
  if (["rotating", "pending_approval", "in_review", "open"].includes(status)) return "warn";
  if (
    ["revoked", "suspended", "deactivated", "rejected", "expired", "invalid_checksum"].includes(
      status
    ) ||
    status.startsWith("denied")
  ) {
    return "err";
  }
  return "neutral";
}
