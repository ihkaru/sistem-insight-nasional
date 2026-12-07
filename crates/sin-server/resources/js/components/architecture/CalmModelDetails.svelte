<script lang="ts">
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import Badge from "@/components/ui/Badge.svelte";
  import type { CalmModelView } from "@/lib/calm-types";

  interface Props {
    model: CalmModelView;
    query: string;
    onDrillDown: (targetKey: string) => void;
  }

  let { model, query, onDrillDown }: Props = $props();
  let activeTab = $state<"nodes" | "flows" | "controls" | "relationships">("nodes");

  $effect(() => {
    void model.model_key;
    activeTab = "nodes";
  });

  const q = $derived(query.trim().toLowerCase());

  const filteredNodes = $derived(
    model.nodes.filter(
      (n) =>
        !q ||
        n.name.toLowerCase().includes(q) ||
        n.id.toLowerCase().includes(q) ||
        n.description.toLowerCase().includes(q) ||
        n.node_type.toLowerCase().includes(q)
    )
  );

  const filteredRels = $derived(
    model.relationships.filter(
      (r) =>
        !q ||
        r.id.toLowerCase().includes(q) ||
        r.source_label.toLowerCase().includes(q) ||
        r.target_labels.some((t) => t.toLowerCase().includes(q)) ||
        r.description.toLowerCase().includes(q)
    )
  );
</script>

<section aria-label="Inspeksi Komponen Model CALM">
  <div class="calm-tabs" role="tablist">
    <button
      type="button"
      class="calm-tab"
      class:is-active={activeTab === "nodes"}
      onclick={() => (activeTab = "nodes")}
    >
      Komponen / Node ({filteredNodes.length})
    </button>
    <button
      type="button"
      class="calm-tab"
      class:is-active={activeTab === "flows"}
      onclick={() => (activeTab = "flows")}
    >
      Alur Proses ({model.flows.length})
    </button>
    <button
      type="button"
      class="calm-tab"
      class:is-active={activeTab === "controls"}
      onclick={() => (activeTab = "controls")}
    >
      Kontrol &amp; Regulasi ({model.controls.length})
    </button>
    <button
      type="button"
      class="calm-tab"
      class:is-active={activeTab === "relationships"}
      onclick={() => (activeTab = "relationships")}
    >
      Relasi ({filteredRels.length})
    </button>
  </div>

  {#if activeTab === "nodes"}
    <div class="calm-inspector-grid">
      {#each filteredNodes as node (node.id)}
        <article class="calm-item-card">
          <div class="calm-item-head">
            <Badge label={node.node_type} tone="brand" />
            <span class="calm-code-chip">{node.id}</span>
          </div>
          <h3 style="margin: 0.35rem 0 0.25rem; font-size: 0.96rem">{node.name}</h3>
          <p style="margin: 0; font-size: 0.85rem; color: var(--ink-muted)">{node.description}</p>
          {#if node.protocols.length > 0}
            <div class="calm-meta-bar">
              {#each node.protocols as proto}
                <Badge label={proto} tone="neutral" />
              {/each}
            </div>
          {/if}
          {#if node.drill_down_key}
            <div style="margin-top: 0.7rem">
              <button
                type="button"
                class="btn btn-primary btn-compact"
                onclick={() => node.drill_down_key && onDrillDown(node.drill_down_key)}
              >
                <span>Buka Subsistem Detail</span>
                <ArrowRight size={14} />
              </button>
            </div>
          {/if}
        </article>
      {/each}
    </div>
  {:else if activeTab === "flows"}
    {#if model.flows.length === 0}
      <p class="calm-item-card">Belum ada definisi alur berurutan pada subsistem ini.</p>
    {:else}
      <div class="calm-inspector-grid">
        {#each model.flows as flow (flow.id)}
          <article class="calm-item-card">
            <div class="calm-item-head">
              <Badge label={`${flow.steps.length} Langkah`} tone="brand" />
              <span class="calm-code-chip">{flow.id}</span>
            </div>
            <h3 style="margin: 0.35rem 0 0.25rem; font-size: 0.96rem">{flow.name}</h3>
            <p style="margin: 0; font-size: 0.85rem; color: var(--ink-muted)">{flow.description}</p>
            <ol class="calm-flow-steps">
              {#each flow.steps as step}
                <li>
                  <span>{step.description}</span>
                  <span class="calm-code-chip">{step.relationship_id}</span>
                </li>
              {/each}
            </ol>
          </article>
        {/each}
      </div>
    {/if}
  {:else if activeTab === "controls"}
    {#if model.controls.length === 0}
      <p class="calm-item-card">Kontrol kepatuhan diwarisi dari model induk Level 1 &amp; standar CALM.</p>
    {:else}
      <div class="calm-inspector-grid">
        {#each model.controls as ctrl (ctrl.id)}
          <article class="calm-item-card">
            <div class="calm-item-head">
              <Badge
                label={ctrl.enforcement_status}
                tone={ctrl.enforcement_status === "enforced" ? "ok" : "warn"}
              />
              <span class="calm-code-chip">{ctrl.id}</span>
            </div>
            <p style="margin: 0.35rem 0; font-size: 0.85rem">{ctrl.description}</p>
            {#if ctrl.legal_basis}
              <p style="margin: 0; font-size: 0.78rem; color: var(--ink-muted)">
                Dasar: {ctrl.legal_basis}
              </p>
            {/if}
            {#if ctrl.principles.length > 0}
              <ul class="calm-flow-steps">
                {#each ctrl.principles as pr}
                  <li>{pr}</li>
                {/each}
              </ul>
            {/if}
          </article>
        {/each}
      </div>
    {/if}
  {:else}
    <div class="calm-inspector-grid">
      {#each filteredRels as rel (rel.id)}
        <article class="calm-item-card">
          <div class="calm-item-head">
            <Badge label={rel.kind} tone="neutral" />
            {#if rel.protocol}
              <Badge label={rel.protocol} tone="brand" />
            {/if}
          </div>
          <p style="margin: 0.25rem 0; font-size: 0.84rem; font-weight: 600">
            {rel.source_label} → {rel.target_labels.join(", ")}
          </p>
          <p style="margin: 0; font-size: 0.83rem; color: var(--ink-muted)">{rel.description}</p>
        </article>
      {/each}
    </div>
  {/if}
</section>
