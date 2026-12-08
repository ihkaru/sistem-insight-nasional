<script lang="ts">
  import Badge from "@/components/ui/Badge.svelte";
  import type { NamedMetricBar } from "@/lib/welfare-types";

  interface Props {
    title: string;
    subtitle: string;
    scope: string;
    source: string;
    items: NamedMetricBar[];
    accentColor?: string;
    maxOverride?: number;
  }

  let { title, subtitle, scope, source, items, accentColor = "var(--brand-teal)", maxOverride }: Props = $props();

  let selectedLabel = $state<string | null>(null);

  const maxVal = $derived(
    maxOverride ?? Math.max(1, ...items.map((x) => Math.abs(x.value)))
  );

  function toggleRow(label: string) {
    selectedLabel = selectedLabel === label ? null : label;
  }
</script>

<figure class="welfare-chart-card">
  <figcaption class="welfare-chart-head">
    <div class="welfare-chart-eyebrow">
      <Badge tone={scope.includes("Kalbar") || scope.includes("Provinsi") ? "warn" : "neutral"}>{scope}</Badge>
    </div>
    <div class="welfare-chart-title-wrap">
      <h3 style="margin: 0; font-size: 0.98rem; line-height: 1.32">{title}</h3>
      <p style="margin: 0.2rem 0 0; font-size: 0.79rem; line-height: 1.42; color: var(--ink-muted)">{subtitle}</p>
    </div>
  </figcaption>

  <div class="welfare-hbar-list">
    {#each items as row (row.label)}
      {@const isSelected = selectedLabel === row.label}
      <button
        type="button"
        class="welfare-hbar-row"
        class:is-highlight={row.highlight}
        class:is-selected={isSelected}
        aria-pressed={isSelected}
        onclick={() => toggleRow(row.label)}
      >
        <div class="welfare-hbar-meta">
          <span class="welfare-hbar-label" class:is-expanded={isSelected} title={row.label}>{row.label}</span>
          <span class="welfare-hbar-val">{row.display_value}</span>
        </div>
        <div class="welfare-bar-track">
          <div
            class="welfare-bar-fill"
            style={`width:${Math.max(4, Math.min(100, (Math.abs(row.value) / maxVal) * 100))}%;background:${row.highlight ? "var(--accent-clay)" : accentColor}`}
          ></div>
        </div>
      </button>
    {/each}
  </div>

  <footer class="data-source-footer">
    <strong>Sumber:</strong> {source}
  </footer>
</figure>
