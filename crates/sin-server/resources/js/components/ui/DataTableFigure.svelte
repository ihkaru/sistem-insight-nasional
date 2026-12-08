<script lang="ts">
  import type { Snippet } from "svelte";
  import Badge from "@/components/ui/Badge.svelte";

  interface Props {
    title: string;
    subtitle?: string;
    source: string;
    scope?: string;
    caption?: string;
    extraClass?: string;
    headerAction?: Snippet;
    icon?: Snippet;
    children: Snippet;
  }

  let {
    title,
    subtitle,
    source,
    scope,
    caption,
    extraClass = "",
    headerAction,
    icon,
    children,
  }: Props = $props();
</script>

<figure class={`welfare-panel data-table-figure ${extraClass}`.trim()}>
  <figcaption class="welfare-chart-head">
    {#if scope || headerAction}
      <div class="welfare-chart-eyebrow">
        {#if scope}
          <Badge tone={scope.includes("Kalbar") || scope.includes("Provinsi") ? "warn" : "neutral"}>
            {scope}
          </Badge>
        {:else}
          <span></span>
        {/if}
        {#if headerAction}
          {@render headerAction()}
        {/if}
      </div>
    {/if}
    <div class="welfare-chart-title-wrap">
      {#if icon}
        <div style="display: flex; align-items: center; gap: 0.45rem; flex-wrap: wrap">
          {@render icon()}
          <h2 style="margin: 0; font-size: 1.05rem; line-height: 1.32">{title}</h2>
        </div>
      {:else}
        <h2 style="margin: 0; font-size: 1.05rem; line-height: 1.32">{title}</h2>
      {/if}
      {#if subtitle}
        <p style="margin: 0.28rem 0 0; font-size: 0.82rem; line-height: 1.45; color: var(--ink-muted)">{subtitle}</p>
      {/if}
    </div>
  </figcaption>

  <div class="table-wrap">
    <table class="welfare-table">
      {#if caption}
        <caption class="sr-only">{caption}</caption>
      {/if}
      {@render children()}
    </table>
  </div>

  <footer class="data-source-footer">
    <strong>Sumber:</strong> {source}
  </footer>
</figure>
