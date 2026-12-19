<script lang="ts">
  import BookOpen from "lucide-svelte/icons/book-open";
  import Code2 from "lucide-svelte/icons/code-2";
  import Database from "lucide-svelte/icons/database";
  import ExternalLink from "lucide-svelte/icons/external-link";
  import FileJson from "lucide-svelte/icons/file-json";
  import KeyRound from "lucide-svelte/icons/key-round";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import ApiKeyRegistryPanel from "@/components/api/ApiKeyRegistryPanel.svelte";
  import ApiDocsExplorer from "@/components/api/ApiDocsExplorer.svelte";

  interface Props {
    total_tables: number;
    allowed_scopes: string[];
  }

  let { total_tables, allowed_scopes }: Props = $props();
  let activeKey = $state("");
  let activeTab = $state<"all" | "keys" | "explorer">("all");
</script>

<AppShell title="Dokumentasi OpenAPI 3.1 & Registrasi API Key · Sistem Insight Nasional" activePath="/api-docs" wide={true}>
  <main class="container" style="max-width: 1240px">
    <section class="calm-hero" style="margin-bottom: 1rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">Open Data &amp; Statistical Progress API · Standar OpenAPI 3.1 + RFC 9457</span>
          <h1 style="margin: 0.25rem 0 0.35rem; font-size: 1.6rem">
            Dokumentasi API Lengkap &amp; Registrasi Mandiri API Key
          </h1>
          <p style="margin: 0; max-width: 82ch; color: var(--ink-muted)">
            Ambil seluruh data statistik bitemporal (JSON &amp; CSV), target makro 2015–2030, progres peta jalan, jadwal rilis resmi, peta Wilkerstat GeoJSON, artikel terpadu, dokumen, &amp; audit kualitas dari <strong>{total_tables} tabel PostgreSQL</strong> tanpa satu pun yang terlewat.
          </p>
        </div>
        <div class="calm-meta-bar" style="margin-top: 0">
          <Badge tone="ok"><ShieldCheck size={12} /> <span>SHA-256 · Show-Once</span></Badge>
          <Badge tone="neutral"><Database size={12} /> <span>{total_tables} Tabel Inti</span></Badge>
          <Badge tone="neutral"><Code2 size={12} /> <span>JSON · CSV · GeoJSON</span></Badge>
        </div>
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Pilih bagian dokumentasi API">
        <button type="button" class="calm-tab" class:is-active={activeTab === "all"} onclick={() => (activeTab = "all")}>
          <BookOpen size={14} /><span>Semua (Kunci + Playground)</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "keys"} onclick={() => (activeTab = "keys")}>
          <KeyRound size={14} /><span>Registrasi &amp; Kelola Kunci</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "explorer"} onclick={() => (activeTab = "explorer")}>
          <Code2 size={14} /><span>Eksplorasi &amp; Coba Endpoint</span>
        </button>
        <a href="/akun" class="calm-tab">
          <KeyRound size={14} /><span>Portal Akun (Multi-Kunci &amp; Grace Rotation)</span>
        </a>
        <a href="/admin/akses" class="calm-tab">
          <ShieldCheck size={14} /><span>Konsol Admin</span>
        </a>
        <a href="/api-docs/scalar" target="_blank" rel="noopener" class="calm-tab">
          <ExternalLink size={14} /><span>Buka Scalar OpenAPI 3.1</span>
        </a>
        <a href="/api/v1/openapi.json" target="_blank" rel="noopener" class="calm-tab">
          <FileJson size={14} /><span>Unduh openapi.json</span>
        </a>
      </div>
    </section>

    <section class="ad-standards">
      <article class="card ad-std-card">
        <strong>1. Kunci Berawalan &amp; Hash SHA-256</strong>
        <p>Kunci <code>sin_live_...</code> acak 256-bit hanya ditampilkan sekali saat registrasi/rotasi; basis data hanya menyimpan hash SHA-256 untuk keamanan.</p>
      </article>
      <article class="card ad-std-card">
        <strong>2. Cakupan Baca Penuh, Nol Data Terlewat</strong>
        <p>Kunci registrasi mandiri membuka akses baca seluruh observasi SDMX+ (termasuk ekspor <code>?format=csv</code>), progres peta jalan, jadwal, peta, artikel, dokumen, dan audit kualitas.</p>
      </article>
      <article class="card ad-std-card">
        <strong>3. Paginasi Cursor &amp; Batas Laju Transparan</strong>
        <p>Gunakan <code>cursor</code> / <code>next_page</code> untuk tarikan data massal tanpa melambat. Header <code>X-RateLimit-Remaining</code> &amp; galat RFC 9457 memudahkan integrasi skrip.</p>
      </article>
    </section>

    {#if activeTab === "all" || activeTab === "keys"}
      <ApiKeyRegistryPanel
        allowedScopes={allowed_scopes}
        {activeKey}
        onApplyKey={(k) => (activeKey = k)}
      />
    {/if}

    {#if activeTab === "all" || activeTab === "explorer"}
      <ApiDocsExplorer
        {activeKey}
        onUpdateKey={(k) => (activeKey = k)}
      />
    {/if}
  </main>
</AppShell>

<style>
  .ad-standards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 260px), 1fr));
    gap: 0.75rem;
    margin-bottom: 1rem;
  }
  .ad-std-card { padding: 0.85rem 0.95rem; }
  .ad-std-card strong { display: block; font-size: 0.88rem; margin-bottom: 0.25rem; color: var(--ink-primary); }
  .ad-std-card p { margin: 0; font-size: 0.81rem; line-height: 1.45; color: var(--ink-secondary); }
</style>
