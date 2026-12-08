<script lang="ts">
  import Search from "lucide-svelte/icons/search";
  import Layers from "lucide-svelte/icons/layers";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import CalmTimelineStrip from "@/components/architecture/CalmTimelineStrip.svelte";
  import CalmDiagramStage from "@/components/architecture/CalmDiagramStage.svelte";
  import CalmModelDetails from "@/components/architecture/CalmModelDetails.svelte";
  import type { CalmPortalReport } from "@/lib/calm-types";

  interface Props {
    active_model_key: string;
    report: CalmPortalReport;
  }

  let { active_model_key, report }: Props = $props();
  let selectedKey = $state("to-be-l1");
  let query = $state("");

  $effect(() => {
    selectedKey = active_model_key;
  });

  const activeModel = $derived(
    report.models.find((m) => m.model_key === selectedKey) ?? report.models[0]
  );

  function selectModel(key: string) {
    selectedKey = key;
    if (typeof window !== "undefined") {
      const u = new URL(window.location.href);
      u.searchParams.set("model", key);
      window.history.replaceState({}, "", u.toString());
    }
  }
</script>

<AppShell
  title="Arsitektur Sistem CALM · Sistem Insight Nasional"
  activePath="/arsitektur"
  wide={true}
>
  <main class="container" style="max-width: 1280px">
    <section class="calm-hero">
      <div class="calm-item-head">
        <div>
          <span class="kicker">Architecture-as-Code · Sumber Tunggal Anti-Drift</span>
          <h1 style="margin: 0.25rem 0 0.35rem; font-size: 1.65rem">
            Arsitektur FINOS CALM &amp; Peta Subsistem L1/L2
          </h1>
          <p style="margin: 0; max-width: 74ch; color: var(--ink-muted)">
            Seluruh diagram dan spesifikasi di halaman ini dibaca langsung dari berkas model JSON CALM dan
            SVG turunan resmi <code>calm docify --export-diagrams svg</code> yang divalidasi sebelum
            commit.
          </p>
        </div>
        <div class="calm-meta-bar" style="margin-top: 0">
          <Badge label={`${report.total_models} Model CALM`} tone="brand" />
          <Badge label={`${report.total_generated_svgs} SVG Resmi`} tone="ok" />
          <Badge label={report.cli_package} tone="neutral" />
        </div>
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Pilih Lapisan Arsitektur CALM">
        {#each report.models as mod (mod.model_key)}
          <button
            type="button"
            class="calm-tab"
            class:is-active={mod.model_key === activeModel.model_key}
            onclick={() => selectModel(mod.model_key)}
          >
            <Layers size={14} />
            <span>{mod.tab_label}</span>
          </button>
        {/each}
      </div>

      <div class="calm-diagram-toolbar" style="margin-bottom: 0">
        <div>
          <strong>{activeModel.name}</strong>
          <p style="margin: 0.25rem 0 0; font-size: 0.86rem; color: var(--ink-muted)">
            {activeModel.description}
          </p>
        </div>
        <label style="display: flex; align-items: center; gap: 0.4rem; min-width: 220px">
          <Search size={15} />
          <input
            type="search"
            placeholder="Cari node, relasi, atau ID..."
            bind:value={query}
            style="width: 100%; padding: 0.4rem 0.65rem; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-page); color: var(--ink-primary)"
          />
        </label>
      </div>

      <div class="calm-meta-bar">
        <Badge label={`Versi ${activeModel.version}`} tone="neutral" />
        <Badge label={activeModel.layer} tone="brand" />
        {#if activeModel.verified_date}
          <Badge label={`Terverifikasi ${activeModel.verified_date}`} tone="ok" />
        {/if}
        <span class="calm-code-chip">{activeModel.unique_id}</span>
      </div>
    </section>

    <CalmDiagramStage model={activeModel} />

    <div style="margin-top: 1.25rem">
      <CalmModelDetails model={activeModel} {query} onDrillDown={selectModel} />
    </div>

    <div style="margin-top: 1.5rem">
      <CalmTimelineStrip moments={report.timeline_moments} onSelectModel={selectModel} />
    </div>
  </main>
</AppShell>
