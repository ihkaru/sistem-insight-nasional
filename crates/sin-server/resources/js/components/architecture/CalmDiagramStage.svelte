<script lang="ts">
  import ExternalLink from "lucide-svelte/icons/external-link";
  import ZoomIn from "lucide-svelte/icons/zoom-in";
  import ZoomOut from "lucide-svelte/icons/zoom-out";
  import RotateCcw from "lucide-svelte/icons/rotate-ccw";
  import Badge from "@/components/ui/Badge.svelte";
  import type { CalmModelView } from "@/lib/calm-types";

  interface Props {
    model: CalmModelView;
  }

  let { model }: Props = $props();
  let selectedFlowId = $state("");
  let zoomPct = $state(100);

  $effect(() => {
    void model.model_key;
    selectedFlowId = "";
    zoomPct = 100;
  });

  const activeDiagramUrl = $derived.by(() => {
    if (selectedFlowId) {
      const flow = model.flows.find((f) => f.id === selectedFlowId);
      if (flow?.svg_url) return flow.svg_url;
    }
    return model.overview_svg_url;
  });

  const activeDiagramTitle = $derived.by(() => {
    if (selectedFlowId) {
      const flow = model.flows.find((f) => f.id === selectedFlowId);
      if (flow) return `Diagram Alur · ${flow.name}`;
    }
    return `Diagram Konteks Utama · ${model.name}`;
  });
</script>

<section class="calm-diagram-card" aria-label="Visualisasi SVG Resmi CALM">
  <div class="calm-diagram-toolbar">
    <div>
      <strong style="font-size: 0.95rem">{activeDiagramTitle}</strong>
      <div class="calm-meta-bar" style="margin-top: 0.35rem">
        <Badge label={`${model.generated_svg_count} SVG CALM Docify`} tone="brand" />
        {#if model.cognitive_budget_max_nodes !== null}
          <Badge
            label={`Node ${model.nodes.length}/${model.cognitive_budget_max_nodes}`}
            tone={model.nodes.length <= model.cognitive_budget_max_nodes ? "ok" : "warn"}
          />
        {:else}
          <Badge label={`${model.nodes.length} Node`} tone="neutral" />
        {/if}
        <span class="calm-code-chip">{model.source_json_path}</span>
      </div>
    </div>

    <div class="calm-meta-bar" style="margin-top: 0">
      <button
        type="button"
        class="btn btn-quiet btn-compact"
        onclick={() => (zoomPct = Math.max(50, zoomPct - 20))}
        aria-label="Perkecil Diagram"
      >
        <ZoomOut size={14} />
      </button>
      <span class="calm-code-chip">{zoomPct}%</span>
      <button
        type="button"
        class="btn btn-quiet btn-compact"
        onclick={() => (zoomPct = Math.min(200, zoomPct + 20))}
        aria-label="Perbesar Diagram"
      >
        <ZoomIn size={14} />
      </button>
      <button
        type="button"
        class="btn btn-quiet btn-compact"
        onclick={() => (zoomPct = 100)}
        aria-label="Reset Zoom Diagram"
      >
        <RotateCcw size={14} />
      </button>
      {#if activeDiagramUrl}
        <a href={activeDiagramUrl} target="_blank" rel="noopener" class="btn btn-quiet btn-compact">
          <ExternalLink size={14} />
          <span>Buka SVG</span>
        </a>
      {/if}
    </div>
  </div>

  {#if model.flows.some((f) => f.svg_url)}
    <div class="calm-tabs" role="tablist" aria-label="Pilih Diagram Overview atau Alur">
      <button
        type="button"
        class="calm-tab"
        class:is-active={selectedFlowId === ""}
        onclick={() => (selectedFlowId = "")}
      >
        Peta Konteks Utama
      </button>
      {#each model.flows as flow (flow.id)}
        {#if flow.svg_url}
          <button
            type="button"
            class="calm-tab"
            class:is-active={selectedFlowId === flow.id}
            onclick={() => (selectedFlowId = flow.id)}
          >
            Alur: {flow.name}
          </button>
        {/if}
      {/each}
    </div>
  {/if}

  {#if activeDiagramUrl}
    <div class="calm-diagram-viewport">
      <img
        src={activeDiagramUrl}
        alt={activeDiagramTitle}
        style={`width: ${zoomPct}%; max-width: none; min-width: 100%;`}
      />
    </div>
    <footer class="data-source-footer" style="margin-top: 0.7rem">
      <strong>Sumber Model Resmi:</strong> <code>{model.source_json_path}</code> · Dirender resmi via FINOS CALM Docify SVG
    </footer>
  {:else}
    <p style="margin: 0.5rem 0 0; color: var(--ink-muted)">
      Diagram SVG belum tersedia untuk lapisan ini. Jalankan <code>bun run calm:docify:all</code>.
    </p>
  {/if}
</section>
