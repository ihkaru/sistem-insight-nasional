<script lang="ts">
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import CheckCircle2 from "lucide-svelte/icons/check-circle-2";
  import Clock3 from "lucide-svelte/icons/clock-3";
  import Badge from "@/components/ui/Badge.svelte";
  import type { WelfareMeterCard } from "@/lib/welfare-types";

  interface Props {
    meters: WelfareMeterCard[];
  }

  let { meters }: Props = $props();

  function toneFor(status: string): "warn" | "ok" | "neutral" {
    if (status === "alert") return "warn";
    if (status === "ok") return "ok";
    return "neutral";
  }
</script>

<section class="welfare-meter-grid" aria-label="Enam Meteran Dashboard 5+1">
  {#each meters as meter (meter.id)}
    <article class="welfare-meter-card" class:is-alert={meter.status === "alert"}>
      <div class="welfare-meter-head">
        <div class="welfare-meter-eyebrow">
          <div class="welfare-meter-code">{meter.code}</div>
          <Badge tone={toneFor(meter.status)}>
            {#if meter.status === "alert"}
              <AlertTriangle size={12} />
            {:else if meter.status === "ok"}
              <CheckCircle2 size={12} />
            {:else}
              <Clock3 size={12} />
            {/if}
            <span>{meter.status_label}</span>
          </Badge>
        </div>
        <div style="min-width: 0">
          <h2 style="margin: 0.1rem 0 0.25rem; font-size: 1.08rem; line-height: 1.3">{meter.title}</h2>
          <p style="margin: 0; font-size: 0.83rem; color: var(--ink-muted)">{meter.subtitle}</p>
        </div>
      </div>

      <p style="margin: 0; font-size: 0.87rem; line-height: 1.48; color: var(--ink-primary)">
        {meter.takeaway}
      </p>

      <div class="welfare-metric-list">
        {#each meter.metrics as metric (metric.label)}
          <div class="welfare-metric-row">
            <div class="welfare-metric-top">
              <strong style="font-size: 0.84rem">{metric.label}</strong>
              <span class="welfare-metric-val">{metric.value}</span>
            </div>
            <div class="welfare-metric-meta">
              <Badge tone={metric.scope_badge.includes("Provinsi") ? "warn" : "neutral"}>
                {metric.scope_badge}
              </Badge>
              <span>Periode: {metric.period}</span>
              <span>· {metric.source_label}</span>
            </div>
            <p style="margin: 0.3rem 0 0; font-size: 0.78rem; color: var(--ink-secondary)">
              {metric.note}
            </p>
          </div>
        {/each}
      </div>

      {#if meter.missing_items.length > 0}
        <div class="welfare-missing-box">
          <strong>Data Belum Tersedia (Masuk Rencana):</strong>
          <ul>
            {#each meter.missing_items as gap (gap)}
              <li>{gap}</li>
            {/each}
          </ul>
        </div>
      {/if}
    </article>
  {/each}
</section>
