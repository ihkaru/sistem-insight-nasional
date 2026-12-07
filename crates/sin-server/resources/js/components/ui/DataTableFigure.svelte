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
    <div>
      {#if icon}
        <div style="display: flex; align-items: center; gap: 0.45rem">
          {@render icon()}
          <h2 style="margin: 0; font-size: 1.05rem">{title}</h2>
        </div>
      {:else}
        <h2 style="margin: 0; font-size: 1.05rem">{title}</h2>
      {/if}
      {#if subtitle}
        <p style="margin: 0.28rem 0 0; font-size: 0.82rem; color: var(--ink-muted)">{subtitle}</p>
      {/if}
    </div>
    {#if scope}
      <Badge tone={scope.includes("Kalbar") || scope.includes("Provinsi") ? "warn" : "neutral"}>
        {scope}
      </Badge>
    {/if}
    {#if headerAction}
      {@render headerAction()}
    {/if}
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
