<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import PenLine from "lucide-svelte/icons/pen-line";
  import { Badge } from "@/components/ui";
  import { tokenizeRichText } from "@/lib/rich-text";
  import type { RoadmapItem } from "@/lib/types";

  interface Props {
    item: RoadmapItem;
    onLogProgress: (item: RoadmapItem) => void;
  }

  let { item, onLogProgress }: Props = $props();

  const descTokens = $derived(tokenizeRichText(item.description));
</script>

<article
  class="cal-card"
  class:is-urgent={item.priority_group === "p0" && item.status !== "done"}
  class:is-done={item.status === "done"}
  data-roadmap-id={item.id}
>
  <div class="cal-card-head">
    <div class="card-meta" style="margin:0;">
      <Badge tone={item.status === "done" ? "ok" : item.priority_group === "p0" ? "warn" : "neutral"}>
        {item.id} · {item.priority_tier}
      </Badge>
      <Badge tone={item.executor_key === "human" ? "warn" : item.executor_key === "hybrid" ? "ok" : "neutral"}>
        {item.executor_human_label}
      </Badge>
      <Badge tone={item.status === "done" || item.is_ready ? "ok" : "neutral"}>
        {item.status === "done" ? "Selesai" : item.is_ready ? "Siap dikerjakan" : "Menunggu prasyarat"}
      </Badge>
    </div>
    {#if item.gate}
      <span class="mono rm-gate">Gerbang: {item.gate}</span>
    {/if}
  </div>

  <h2 class="cal-card-title">{item.title}</h2>

  <p class="cal-note">
    {#each descTokens as token}
      {#if token.kind === "link"}
        <a href={token.href} target="_blank" rel="noopener noreferrer" title={token.href}>{token.label}</a>
      {:else if token.kind === "code"}
        <code>{token.value}</code>
      {:else}
        {token.value}
      {/if}
    {/each}
  </p>

  {#if item.unmet_dependencies.length > 0}
    <div class="rm-deps">
      <strong>Menunggu penyelesaian:</strong> {item.unmet_dependencies.join(", ")}
    </div>
  {/if}

  {#if item.next_actions.length > 0}
    <ul class="rm-actions">
      {#each item.next_actions as act}
        <li>
          {#each tokenizeRichText(act) as token}
            {#if token.kind === "link"}
              <a href={token.href} target="_blank" rel="noopener noreferrer" title={token.href}>{token.label}</a>
            {:else if token.kind === "code"}
              <code>{token.value}</code>
            {:else}
              {token.value}
            {/if}
          {/each}
        </li>
      {/each}
    </ul>
  {/if}

  <div class="cal-card-foot">
    <div class="rm-foot-tags">
      {#if item.related_url}
        {#if item.related_url.startsWith("/deck/")}
          <a href={item.related_url} class="btn btn-teal btn-compact">{item.related_label}</a>
        {:else}
          <Link href={item.related_url} class="btn btn-teal btn-compact">{item.related_label}</Link>
        {/if}
      {/if}
      {#each item.role_labels as rl}
        <Badge tone="neutral">{rl}</Badge>
      {/each}
    </div>
    {#if item.status !== "done"}
      <button type="button" class="btn btn-compact" onclick={() => onLogProgress(item)}>
        <PenLine size={14} /><span>Catat Progres</span>
      </button>
    {/if}
  </div>
</article>

<style>
  .rm-gate {
    font-size: 0.74rem;
    color: var(--ink-muted);
    overflow-wrap: anywhere;
  }
  .rm-deps {
    font-size: 0.86rem;
    color: var(--ink-secondary);
    margin-bottom: 0.55rem;
    overflow-wrap: anywhere;
  }
  .rm-actions {
    margin: 0 0 0.7rem;
    padding-left: 1.2rem;
    font-size: 0.86rem;
    color: var(--ink-secondary);
  }
  .rm-foot-tags {
    display: flex;
    gap: 0.4rem;
    flex-wrap: wrap;
    align-items: center;
    min-width: 0;
  }
</style>
