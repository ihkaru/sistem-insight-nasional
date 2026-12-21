<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Badge from "@/components/ui/Badge.svelte";
  import type { TimelineItem } from "@/lib/types";
  import { formatCountdown, formatShortIdDate } from "@/lib/timeline-math";

  interface Props {
    items: TimelineItem[];
    hidden: boolean;
    showAgendaDesktop?: boolean;
    onSelect: (item: TimelineItem) => void;
  }

  let { items, hidden, showAgendaDesktop = false, onSelect }: Props = $props();
</script>

<div
  class="tl-mobile-list"
  class:is-hidden={hidden}
  class:is-agenda-shown={showAgendaDesktop}
  aria-label="Daftar Agenda dan Timeline"
>
  {#each items as item (item.id)}
    <button
      type="button"
      class="tl-mcard"
      class:is-urgent={item.days_remaining !== null && item.days_remaining <= 30 && item.status !== "done"}
      animate:flip={{ duration: 200 }}
      transition:fade={{ duration: 120 }}
      onclick={() => onSelect(item)}
    >
      <div class="card-meta">
        <Badge tone={item.status === "done" ? "ok" : item.days_remaining !== null && item.days_remaining <= 30 ? "warn" : "neutral"}>
          {item.status === "done" ? "Selesai" : formatCountdown(item.days_remaining)}
        </Badge>
        <Badge tone="neutral">{item.source_label}</Badge>
        {#if item.needs_local_confirmation}
          <Badge tone="warn">Perlu Konfirmasi</Badge>
        {/if}
      </div>

      <div class="tl-row-title" style="font-size: 0.96rem;">{item.title}</div>
      {#if item.summary}
        <p class="tl-mcard-summary">{item.summary}</p>
      {/if}

      <div class="tl-mrange">
        <div class="tl-mrange-bar src-{item.source_kind} {item.status === 'done' ? 'is-done' : ''}">
          <span>Mulai: {formatShortIdDate(item.start_date)}</span>
          <span>Akhir: {formatShortIdDate(item.end_date)}</span>
        </div>

        <div class="card-meta" style="margin: 0.55rem 0 0;">
          {#each (item.labels ?? []).slice(0, 3) as lbl}
            <Badge tone="neutral">{lbl}</Badge>
          {/each}
        </div>
      </div>
    </button>
  {/each}
</div>
