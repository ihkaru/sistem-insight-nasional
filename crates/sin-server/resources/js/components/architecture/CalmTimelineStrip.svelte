<script lang="ts">
  import Badge from "@/components/ui/Badge.svelte";
  import type { CalmTimelineMomentView } from "@/lib/calm-types";

  interface Props {
    moments: CalmTimelineMomentView[];
    onSelectModel: (key: string) => void;
  }

  let { moments, onSelectModel }: Props = $props();
</script>

<section aria-label="Linimasa Evolusi Arsitektur CALM">
  <h2 class="section-title">Linimasa Evolusi Arsitektur (CALM Timeline)</h2>
  <div class="calm-timeline-grid">
    {#each moments as moment (moment.id)}
      <button
        type="button"
        class="calm-moment-card"
        class:is-current={moment.is_current}
        onclick={() => moment.target_model_key && onSelectModel(moment.target_model_key)}
      >
        <div class="calm-item-head">
          <span class="calm-code-chip">{moment.valid_from ?? "Target Q1 2027"}</span>
          {#if moment.is_current}
            <Badge label="Aktif Berjalan" tone="ok" />
          {/if}
        </div>
        <h3 style="margin: 0.35rem 0 0.25rem; font-size: 0.96rem">{moment.name}</h3>
        <p style="margin: 0; font-size: 0.84rem; color: var(--ink-muted)">{moment.description}</p>
      </button>
    {/each}
  </div>
</section>
