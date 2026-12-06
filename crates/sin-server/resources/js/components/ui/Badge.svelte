<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    tone?: "ok" | "warn" | "neutral" | "err";
    children: Snippet;
  }

  let { tone = "neutral", children }: Props = $props();
</script>

<span class="badge badge-{tone}">
  {@render children()}
</span>
