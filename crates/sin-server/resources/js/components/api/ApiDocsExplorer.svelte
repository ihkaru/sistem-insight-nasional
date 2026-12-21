<script lang="ts">
  import { onMount } from "svelte";
  import Check from "lucide-svelte/icons/check";
  import Copy from "lucide-svelte/icons/copy";
  import Lock from "lucide-svelte/icons/lock";
  import Play from "lucide-svelte/icons/play";
  import Search from "lucide-svelte/icons/search";
  import Unlock from "lucide-svelte/icons/unlock";
  import Badge from "@/components/ui/Badge.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import {
    buildCodeSnippet,
    parseOpenApiSpec,
    resolveEndpointUrl,
    type OpenApiEndpoint,
    type ParsedOpenApi,
  } from "@/lib/api-docs-helpers";

  interface Props {
    activeKey: string;
    onUpdateKey: (k: string) => void;
  }

  let { activeKey, onUpdateKey }: Props = $props();

  let spec = $state<ParsedOpenApi | null>(null);
  let loadError = $state<string | null>(null);
  let activeTag = $state("Semua");
  let query = $state("");
  let expandedId = $state<string | null>("GET:/macro-targets");
  let snippetLang = $state<"curl" | "python" | "js" | "r">("curl");
  let paramValues = $state<Record<string, Record<string, string>>>({});
  let runOutput = $state<Record<string, { status: number; ms: number; remaining: string | null; body: string }>>({});
  let runningId = $state<string | null>(null);
  let copiedId = $state<string | null>(null);
  let origin = $state("https://sin.dvlpid.my.id");

  onMount(async () => {
    origin = window.location.origin;
    try {
      const res = await fetch("/api/v1/openapi.json");
      const raw = await res.json();
      spec = parseOpenApiSpec(raw);
    } catch (e) {
      loadError = e instanceof Error ? e.message : "Gagal memuat /api/v1/openapi.json";
    }
  });

  const filteredEndpoints = $derived.by(() => {
    if (!spec) return [];
    const q = query.trim().toLowerCase();
    return spec.endpoints.filter((ep) => {
      if (activeTag !== "Semua" && ep.tag !== activeTag) return false;
      if (!q) return true;
      return (
        ep.path.toLowerCase().includes(q) ||
        ep.summary.toLowerCase().includes(q) ||
        ep.tag.toLowerCase().includes(q)
      );
    });
  });

  function getParamMap(epId: string): Record<string, string> {
    return paramValues[epId] ?? {};
  }

  function setParam(epId: string, name: string, value: string) {
    paramValues = {
      ...paramValues,
      [epId]: { ...(paramValues[epId] ?? {}), [name]: value },
    };
  }

  async function tryEndpoint(ep: OpenApiEndpoint) {
    runningId = ep.id;
    const url = resolveEndpointUrl(ep, getParamMap(ep.id), "");
    const headers: Record<string, string> = {};
    if (activeKey.trim()) headers["X-API-Key"] = activeKey.trim();
    const t0 = performance.now();
    try {
      const res = await fetch(url, { method: ep.method, headers });
      const ms = Math.round(performance.now() - t0);
      const ctype = res.headers.get("content-type") ?? "";
      const txt = await res.text();
      let pretty = txt;
      if (ctype.includes("json")) {
        try {
          pretty = JSON.stringify(JSON.parse(txt), null, 2);
        } catch {
          // keep raw
        }
      }
      runOutput = {
        ...runOutput,
        [ep.id]: {
          status: res.status,
          ms,
          remaining: res.headers.get("x-ratelimit-remaining"),
          body: pretty.slice(0, 6000) + (pretty.length > 6000 ? "\n… (dipotong untuk pratinjau)" : ""),
        },
      };
    } catch (e) {
      runOutput = {
        ...runOutput,
        [ep.id]: {
          status: 0,
          ms: Math.round(performance.now() - t0),
          remaining: null,
          body: e instanceof Error ? e.message : "Gagal menjalankan permintaan.",
        },
      };
    } finally {
      runningId = null;
    }
  }

  async function copySnippet(ep: OpenApiEndpoint) {
    const code = buildCodeSnippet(snippetLang, ep, getParamMap(ep.id), activeKey, origin);
    try {
      await navigator.clipboard.writeText(code);
      copiedId = ep.id;
      setTimeout(() => (copiedId = null), 1500);
    } catch {
      // Ignore
    }
  }
</script>

<section class="ae-wrap" aria-label="Eksplorasi Interaktif Seluruh Endpoint OpenAPI 3.1">
  <div class="ae-toolbar card">
    <div class="ae-search-row">
      <div class="ae-input-icon">
        <Search size={15} />
        <input type="search" bind:value={query} placeholder="Cari endpoint, indikator, geojson, progres, CSV..." />
      </div>
      <div class="ae-key-box">
        <span style="font-size:0.75rem; font-weight:700; color:var(--ink-muted)">Kunci Playground:</span>
        <input
          type="password"
          value={activeKey}
          oninput={(e) => onUpdateKey((e.currentTarget as HTMLInputElement).value)}
          placeholder="Tempel sin_live_... (otomatis terisi setelah daftar)"
        />
      </div>
    </div>

    {#if spec}
      <div class="ae-tags" role="group" aria-label="Filter kategori endpoint">
        <button type="button" class="ae-tag" class:is-on={activeTag === "Semua"} onclick={() => (activeTag = "Semua")}>
          Semua ({spec.endpoints.length})
        </button>
        {#each spec.tags as t (t.name)}
          {@const count = spec.endpoints.filter((e) => e.tag === t.name).length}
          {#if count > 0}
            <button type="button" class="ae-tag" class:is-on={activeTag === t.name} onclick={() => (activeTag = t.name)}>
              {t.name} ({count})
            </button>
          {/if}
        {/each}
      </div>
    {/if}
  </div>

  {#if loadError}
    <p style="color:var(--status-err)">{loadError}</p>
  {:else if !spec}
    <p style="color:var(--ink-muted)">Memuat spesifikasi OpenAPI 3.1 langsung dari /api/v1/openapi.json...</p>
  {:else if filteredEndpoints.length === 0}
    <EmptyState
      title="Tidak ada endpoint yang cocok"
      description="Ubah kata kunci pencarian atau pilih ulang kategori endpoint."
      actionLabel="Tampilkan Semua Endpoint"
      onAction={() => { activeTag = "Semua"; query = ""; }}
    />
  {:else}
    <div class="ae-list">
      {#each filteredEndpoints as ep (ep.id)}
        {@const open = expandedId === ep.id}
        {@const res = runOutput[ep.id]}
        <article class="card ae-ep" class:is-open={open}>
          <button type="button" class="ae-ep-head" onclick={() => (expandedId = open ? null : ep.id)}>
            <div style="display:flex; align-items:center; gap:0.5rem; flex-wrap:wrap">
              <span class={`ae-method m-${ep.method.toLowerCase()}`}>{ep.method}</span>
              <code class="ae-path">/api/v1{ep.path}</code>
              {#if ep.requiresAuth}
                <Badge tone="warn"><Lock size={11} /> <span>API Key</span></Badge>
              {:else}
                <Badge tone="ok"><Unlock size={11} /> <span>Publik</span></Badge>
              {/if}
            </div>
            <span class="ae-sum">{ep.summary}</span>
          </button>

          {#if open}
            <div class="ae-ep-body">
              {#if ep.description}
                <p style="margin:0 0 0.65rem; font-size:0.84rem; color:var(--ink-secondary)">{ep.description}</p>
              {/if}

              {#if ep.parameters.length > 0}
                <div class="ae-params">
                  {#each ep.parameters as p (p.name)}
                    <label class="ae-param">
                      <span><code>{p.name}</code> ({p.in}){p.required ? " *" : ""}</span>
                      <input
                        type="text"
                        value={getParamMap(ep.id)[p.name] ?? ""}
                        oninput={(e) => setParam(ep.id, p.name, (e.currentTarget as HTMLInputElement).value)}
                        placeholder={p.example ?? p.description ?? ""}
                      />
                    </label>
                  {/each}
                </div>
              {/if}

              <div class="ae-actions">
                {#if ep.method === "GET"}
                  <button type="button" class="btn btn-primary btn-compact" disabled={runningId === ep.id} onclick={() => tryEndpoint(ep)}>
                    <Play size={13} />
                    <span>{runningId === ep.id ? "Menjalankan..." : "Coba Langsung (Try It Out)"}</span>
                  </button>
                {:else}
                  <Badge tone="neutral">Gunakan contoh kode atau formulir registrasi di atas untuk metode {ep.method}</Badge>
                {/if}
                <div style="display:flex; gap:0.3rem; align-items:center; flex-wrap:wrap">
                  {#each (["curl", "python", "js", "r"] as const) as lang (lang)}
                    <button type="button" class="ae-tag" class:is-on={snippetLang === lang} onclick={() => (snippetLang = lang)}>
                      {lang.toUpperCase()}
                    </button>
                  {/each}
                  <button type="button" class="btn btn-quiet btn-compact" onclick={() => copySnippet(ep)}>
                    {#if copiedId === ep.id}<Check size={13} /><span>Disalin</span>{:else}<Copy size={13} /><span>Salin</span>{/if}
                  </button>
                </div>
              </div>

              <pre class="ae-code">{buildCodeSnippet(snippetLang, ep, getParamMap(ep.id), activeKey, origin)}</pre>

              {#if res}
                <div class="ae-resp">
                  <div class="ae-resp-bar">
                    <Badge tone={res.status >= 200 && res.status < 300 ? "ok" : "warn"}>HTTP {res.status}</Badge>
                    <span>{res.ms} ms</span>
                    {#if res.remaining !== null}<span>Sisa kuota/menit: {res.remaining}</span>{/if}
                  </div>
                  <pre class="ae-code">{res.body}</pre>
                </div>
              {/if}
            </div>
          {/if}
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .ae-toolbar { padding:0.9rem 1rem; margin-bottom:0.9rem; display:flex; flex-direction:column; gap:0.7rem; }
  .ae-search-row { display:grid; grid-template-columns:repeat(auto-fit, minmax(min(100%, 260px), 1fr)); gap:0.65rem; }
  .ae-input-icon { display:flex; align-items:center; gap:0.45rem; border:1px solid var(--border-control); border-radius:var(--radius-sm); padding:0.35rem 0.65rem; min-height:44px; background:var(--bg-page); min-width:0; }
  .ae-input-icon input { border:0; background:transparent; width:100%; min-width:0; color:var(--ink-primary); font-size:0.86rem; outline:none; }
  .ae-key-box { display:flex; align-items:center; gap:0.45rem; flex-wrap:wrap; min-width:0; }
  .ae-key-box input { flex:1 1 180px; min-width:0; min-height:44px; border:1px solid var(--border-control); border-radius:var(--radius-sm); padding:0.42rem 0.65rem; background:var(--bg-page); color:var(--ink-primary); font-family:var(--font-mono); font-size:0.8rem; }
  .ae-tags { display:flex; flex-wrap:wrap; gap:0.35rem; }
  .ae-tag { border:1px solid var(--border-control); background:var(--bg-page); color:var(--ink-secondary); border-radius:var(--radius-sm); padding:0.34rem 0.68rem; min-height:44px; font-size:0.78rem; font-weight:600; cursor:pointer; }
  .ae-tag.is-on { background:var(--brand-fill); color:var(--on-brand-fill); border-color:var(--brand-fill); }
  .ae-list { display:flex; flex-direction:column; gap:0.55rem; }
  .ae-ep { padding:0; overflow:hidden; min-width:0; }
  .ae-ep-head { width:100%; min-width:0; min-height:44px; text-align:left; border:0; background:transparent; padding:0.75rem 0.95rem; cursor:pointer; display:flex; flex-direction:column; gap:0.3rem; color:inherit; }
  .ae-method { font-family:var(--font-mono); font-size:0.72rem; font-weight:800; padding:0.15rem 0.45rem; border-radius:4px; color:#fff; flex-shrink:0; }
  .m-get { background:var(--brand-teal); }
  .m-post { background:var(--accent-clay); }
  .m-patch { background:var(--status-warn); }
  .ae-path { font-family:var(--font-mono); font-size:0.86rem; font-weight:700; color:var(--ink-primary); overflow-wrap:anywhere; min-width:0; }
  .ae-sum { font-size:0.83rem; color:var(--ink-secondary); overflow-wrap:anywhere; }
  .ae-ep-body { padding:0 0.95rem 0.95rem; border-top:1px solid var(--border-rule); padding-top:0.75rem; min-width:0; }
  .ae-params { display:grid; grid-template-columns:repeat(auto-fit, minmax(min(100%, 180px), 1fr)); gap:0.5rem; margin-bottom:0.7rem; }
  .ae-param { display:flex; flex-direction:column; gap:0.2rem; font-size:0.75rem; color:var(--ink-secondary); min-width:0; }
  .ae-param input { min-height:44px; width:100%; min-width:0; padding:0.42rem 0.6rem; border:1px solid var(--border-control); border-radius:var(--radius-sm); background:var(--bg-page); color:var(--ink-primary); font-family:var(--font-mono); font-size:0.8rem; }
  .ae-actions { display:flex; justify-content:space-between; align-items:center; gap:0.5rem; flex-wrap:wrap; margin-bottom:0.6rem; }
  .ae-code { margin:0; padding:0.65rem; border-radius:6px; background:var(--bg-page); border:1px solid var(--border-rule); font-family:var(--font-mono); font-size:0.75rem; overflow-x:auto; max-height:280px; }
  .ae-resp { margin-top:0.65rem; }
  .ae-resp-bar { display:flex; align-items:center; gap:0.65rem; font-family:var(--font-mono); font-size:0.75rem; color:var(--ink-muted); margin-bottom:0.35rem; }
</style>
