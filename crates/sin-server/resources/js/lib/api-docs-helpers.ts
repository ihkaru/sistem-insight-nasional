export interface OpenApiParam {
  name: string;
  in: "query" | "path" | "header";
  required?: boolean;
  description?: string;
  example?: string;
  enumValues?: string[];
  defaultVal?: string;
}

export interface OpenApiEndpoint {
  id: string;
  method: "GET" | "POST" | "PATCH" | "DELETE";
  path: string;
  tag: string;
  summary: string;
  description: string;
  requiresAuth: boolean;
  parameters: OpenApiParam[];
}

export interface OpenApiTagMeta {
  name: string;
  description: string;
}

export interface ParsedOpenApi {
  title: string;
  version: string;
  description: string;
  tags: OpenApiTagMeta[];
  endpoints: OpenApiEndpoint[];
}

export function parseOpenApiSpec(raw: Record<string, unknown>): ParsedOpenApi {
  const info = (raw.info as Record<string, unknown>) ?? {};
  const tagsRaw = (raw.tags as Array<{ name: string; description?: string }>) ?? [];
  const tags: OpenApiTagMeta[] = tagsRaw.map((t) => ({
    name: t.name,
    description: t.description ?? "",
  }));

  const paths = (raw.paths as Record<string, Record<string, Record<string, unknown>>>) ?? {};
  const endpoints: OpenApiEndpoint[] = [];

  for (const [path, methods] of Object.entries(paths)) {
    for (const [m, op] of Object.entries(methods)) {
      const method = m.toUpperCase() as OpenApiEndpoint["method"];
      if (!["GET", "POST", "PATCH", "DELETE"].includes(method)) continue;
      const opTags = (op.tags as string[]) ?? [];
      const paramsRaw = (op.parameters as Array<Record<string, unknown>>) ?? [];
      const parameters: OpenApiParam[] = paramsRaw.map((p) => {
        const schema = (p.schema as Record<string, unknown>) ?? {};
        return {
          name: String(p.name ?? ""),
          in: (p.in as OpenApiParam["in"]) ?? "query",
          required: Boolean(p.required),
          description: p.description ? String(p.description) : undefined,
          example:
            schema.example !== undefined
              ? String(schema.example)
              : schema.default !== undefined
                ? String(schema.default)
                : undefined,
          enumValues: Array.isArray(schema.enum) ? schema.enum.map(String) : undefined,
          defaultVal: schema.default !== undefined ? String(schema.default) : undefined,
        };
      });
      const sec = op.security as unknown[] | undefined;
      endpoints.push({
        id: `${method}:${path}`,
        method,
        path,
        tag: opTags[0] ?? "Umum",
        summary: String(op.summary ?? path),
        description: String(op.description ?? ""),
        requiresAuth: Array.isArray(sec) && sec.length > 0,
        parameters,
      });
    }
  }

  return {
    title: String(info.title ?? "Sistem Insight Nasional API"),
    version: String(info.version ?? "1.2.0"),
    description: String(info.description ?? ""),
    tags,
    endpoints,
  };
}

export function resolveEndpointUrl(
  ep: OpenApiEndpoint,
  values: Record<string, string>,
  origin = "",
): string {
  let path = ep.path;
  const query = new URLSearchParams();
  for (const p of ep.parameters) {
    const raw = (values[p.name] ?? "").trim();
    if (p.in === "path") {
      const val = raw || p.example || `{${p.name}}`;
      path = path.replace(`{${p.name}}`, encodeURIComponent(val));
    } else if (p.in === "query" && raw) {
      query.set(p.name, raw);
    }
  }
  const qs = query.toString();
  return `${origin}/api/v1${path}${qs ? `?${qs}` : ""}`;
}

export function buildCodeSnippet(
  lang: "curl" | "python" | "js" | "r",
  ep: OpenApiEndpoint,
  values: Record<string, string>,
  apiKey: string,
  origin: string,
): string {
  const url = resolveEndpointUrl(ep, values, origin);
  const key = apiKey.trim() || "sin_live_GANTI_DENGAN_KUNCI_ANDA";
  const authHeader = ep.requiresAuth;

  if (lang === "curl") {
    return authHeader
      ? `curl -sS -X ${ep.method} "${url}" \\\n  -H "X-API-Key: ${key}"`
      : `curl -sS -X ${ep.method} "${url}"`;
  }
  if (lang === "python") {
    const hdr = authHeader ? `headers = {"X-API-Key": "${key}"}\n` : "headers = {}\n";
    return `import requests\n\nurl = "${url}"\n${hdr}resp = requests.request("${ep.method}", url, headers=headers, timeout=30)\nresp.raise_for_status()\nprint(resp.json() if "json" in resp.headers.get("content-type", "") else resp.text[:500])`;
  }
  if (lang === "js") {
    const hdr = authHeader ? `,\n  headers: { "X-API-Key": "${key}" }` : "";
    return `const res = await fetch("${url}", {\n  method: "${ep.method}"${hdr}\n});\nconst data = res.headers.get("content-type")?.includes("csv") ? await res.text() : await res.json();\nconsole.log(data);`;
  }
  // R (httr2) — populer di kalangan statistisi BPS & akademisi
  const hdr = authHeader ? ` |>\n  req_headers("X-API-Key" = "${key}")` : "";
  return `library(httr2)\n\nresp <- request("${url}") |>\n  req_method("${ep.method}")${hdr} |>\n  req_perform()\nresp_body_json(resp)`;
}
