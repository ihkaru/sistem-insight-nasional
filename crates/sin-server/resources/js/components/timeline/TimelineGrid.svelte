<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Badge from "@/components/ui/Badge.svelte";
  import type { TimelineItem } from "@/lib/types";
  import {
    computeBarGeometry,
    formatCountdown,
    formatShortIdDate,
    type TimelineScale,
  } from "@/lib/timeline-math";

  interface Props {
    items: TimelineItem[];
    scale: TimelineScale;
    forceScroll: boolean;
    hiddenDesktop?: boolean;
    boardEl?: HTMLDivElement | null;
    onSelect: (item: TimelineItem) => void;
  }

  let { items, scale, forceScroll, hiddenDesktop = false, boardEl = $bindable(null), onSelect }: Props = $props();
</script>

<div
  class="tl-board"
  class:force-scroll={forceScroll}
  class:is-hidden-desktop={hiddenDesktop}
  bind:this={boardEl}
>
  <div class="tl-canvas" style="--tl-min-width: {scale.minWidthPx}px;">
    <div class="tl-row is-header">
      <div class="tl-left">Item · Urut Tenggat Akhir ↑ lalu Mulai ↑</div>
      <div class="tl-right">
        <div
          class="tl-cols"
          style="grid-template-columns: repeat({scale.columns.length}, minmax(0, 1fr));"
        >
          {#each scale.columns as col (col.key)}
            <div class="tl-col-cell">{col.label}</div>
          {/each}
        </div>
        {#if scale.todayPct !== null}
          <div class="tl-today-line" style="left: {scale.todayPct}%;">
            <span class="tl-today-tag">Hari Ini</span>
          </div>
        {/if}
      </div>
    </div>

    {#each items as item (item.id)}
      {@const geom = computeBarGeometry(item, scale)}
      <div class="tl-row" animate:flip={{ duration: 220 }} transition:fade={{ duration: 130 }}>
        <div
          class="tl-left"
          role="button"
          tabindex="0"
          onclick={() => onSelect(item)}
          onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); onSelect(item); } }}
        >
          <div class="tl-row-title">{item.title}</div>
          <div class="tl-row-sub">
            <span>{item.id}</span>
            <span>·</span>
            <span>{formatShortIdDate(item.start_date)} → {formatShortIdDate(item.end_date)}</span>
            <Badge tone={item.days_remaining !== null && item.days_remaining <= 30 && item.status !== "done" ? "warn" : "neutral"}>
              {item.status === "done" ? "Selesai" : formatCountdown(item.days_remaining)}
            </Badge>
          </div>
        </div>

        <div class="tl-right">
          <div
            class="tl-cols"
            style="grid-template-columns: repeat({scale.columns.length}, minmax(0, 1fr));"
          >
            {#each scale.columns as col (col.key)}
              <div class="tl-col-cell"></div>
            {/each}
          </div>
          {#if scale.todayPct !== null}
            <div class="tl-today-line" style="left: {scale.todayPct}%;"></div>
          {/if}

          {#if geom.visible}
            <button
              type="button"
              class="tl-bar src-{item.source_kind} {item.status === 'done' ? 'is-done' : ''} {item.date_certainty === 'estimasi' ? 'is-estimasi' : ''}"
              style="margin-left: {geom.leftPct}%; width: {geom.widthPct}%;"
              onclick={() => onSelect(item)}
              title="{item.title} ({item.start_date} s.d. {item.end_date})"
            >
              <span style="min-width:0; overflow:hidden; text-overflow:ellipsis;">{item.source_label}</span>
              {#if geom.widthPct >= 11}
                <span class="mono" style="flex-shrink:0; opacity: 0.9; font-size: 0.68rem;">{formatShortIdDate(item.end_date)}</span>
              {/if}
            </button>
          {:else}
            <button
              type="button"
              class="btn btn-quiet btn-compact"
              style="margin-left: 0.75rem; z-index: 5;"
              onclick={() => onSelect(item)}
            >
              Di luar jendela zoom ({formatShortIdDate(item.end_date)})
            </button>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</div>
