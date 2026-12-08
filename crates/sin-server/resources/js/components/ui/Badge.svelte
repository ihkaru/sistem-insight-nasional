<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    tone?: "ok" | "warn" | "neutral" | "err" | "brand";
    label?: string;
    children?: Snippet;
  }

  let { tone = "neutral", label, children }: Props = $props();
</script>

<span class="badge badge-{tone}">
  {#if children}
    {@render children()}
  {:else if label}
    {label}
  {/if}
</span>
