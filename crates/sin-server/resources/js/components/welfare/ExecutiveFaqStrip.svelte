<script lang="ts">
  import HelpCircle from "lucide-svelte/icons/help-circle";
  import Presentation from "lucide-svelte/icons/presentation";
  import Badge from "@/components/ui/Badge.svelte";
  import { buildExecutiveFaqItems } from "@/lib/executive-faq";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
    onOpenFaqSlide?: (slideIdx: number) => void;
  }

  let { report, onOpenFaqSlide }: Props = $props();
  const items = $derived(buildExecutiveFaqItems(report));
</script>

<section id="tanya-jawab-rapat" class="efaq-section" aria-label="Tanya Jawab Cepat Rapat Pimpinan">
  <div class="efaq-head">
    <div>
      <span class="kicker">Jawaban Cepat Forum Bapperida · Sekda · Dinsos · Kepala OPD</span>
      <h2 style="margin: 0.2rem 0 0.25rem; font-size: 1.22rem">
        5 Pertanyaan Paling Sering Ditanyakan di Rapat (TPAK, DTSEN, &amp; Kemiskinan)
      </h2>
      <p style="margin: 0; font-size: 0.85rem; color: var(--ink-muted)">
        Dirancang dengan pola <em>jawaban inti dulu</em> agar pimpinan langsung paham dalam 5 detik tanpa istilah teknis berbelit. Klik pertanyaan untuk membuka rincian dan dasar hukum.
      </p>
    </div>
    {#if onOpenFaqSlide}
      <button type="button" class="btn btn-primary btn-compact" onclick={() => onOpenFaqSlide(1)}>
        <Presentation size={14} />
        <span>Paparkan TPAK &amp; DTSEN</span>
      </button>
    {/if}
  </div>

  <div class="efaq-list">
    {#each items as item, idx (item.id)}
      <details class="efaq-card" open={idx < 2}>
        <summary class="efaq-summary">
          <div class="efaq-summary-main">
            <div class="efaq-meta-row">
              <Badge tone={idx < 2 ? "warn" : "neutral"}>
                <HelpCircle size={12} />
                <span>{item.badge}</span>
              </Badge>
            </div>
            <strong class="efaq-q">{item.question}</strong>
            <p class="efaq-lead">{item.headline_answer}</p>
          </div>
          <span class="efaq-chevron" aria-hidden="true">Rincian</span>
        </summary>
        <div class="efaq-body">
          <ul class="efaq-bullets">
            {#each item.bullets as bullet (bullet)}
              <li>{bullet}</li>
            {/each}
          </ul>
          <p class="efaq-action"><strong>Tindak lanjut rapat:</strong> {item.action_hint}</p>
          <footer class="data-source-footer" style="margin-top: 0.45rem">
            <strong>Sumber:</strong> {item.source}
          </footer>
        </div>
      </details>
    {/each}
  </div>
</section>

<style>
  .efaq-section { margin: 1.2rem 0 1.4rem; scroll-margin-top: 5.5rem; }
  .efaq-head {
    display: flex; justify-content: space-between; align-items: flex-start;
    gap: 0.75rem; flex-wrap: wrap; margin-bottom: 0.8rem;
  }
  .efaq-list { display: flex; flex-direction: column; gap: 0.65rem; }
  .efaq-card {
    background: var(--bg-sheet); border: 1px solid var(--border-rule);
    border-radius: var(--radius-md); overflow: hidden;
  }
  .efaq-card[open] { border-color: var(--border-strong); }
  .efaq-summary {
    list-style: none; cursor: pointer; padding: 0.9rem 1.05rem;
    display: flex; align-items: flex-start; justify-content: space-between; gap: 0.75rem;
    min-height: 44px;
  }
  .efaq-summary::-webkit-details-marker { display: none; }
  .efaq-summary-main { display: flex; flex-direction: column; gap: 0.3rem; min-width: 0; flex: 1; }
  .efaq-meta-row { display: flex; align-items: center; gap: 0.4rem; flex-wrap: wrap; }
  .efaq-q { font-size: 0.98rem; line-height: 1.35; color: var(--ink-primary); }
  .efaq-lead { margin: 0; font-size: 0.87rem; line-height: 1.48; color: var(--ink-secondary); }
  .efaq-chevron {
    flex-shrink: 0; font-size: 0.74rem; font-family: var(--font-mono); font-weight: 700;
    color: var(--brand-teal); padding: 0.2rem 0.5rem; border-radius: 999px;
    border: 1px solid var(--border-rule); background: var(--bg-subtle);
  }
  .efaq-body {
    padding: 0.1rem 1.05rem 0.95rem; border-top: 1px dashed var(--border-rule);
    background: var(--bg-subtle);
  }
  .efaq-bullets {
    margin: 0.65rem 0 0; padding-left: 1.15rem;
    display: flex; flex-direction: column; gap: 0.38rem;
    font-size: 0.86rem; line-height: 1.5; color: var(--ink-primary);
  }
  .efaq-action {
    margin: 0.6rem 0 0; padding: 0.45rem 0.65rem; border-radius: var(--radius-sm);
    border-left: 3px solid var(--brand-teal); background: var(--bg-sheet);
    font-size: 0.83rem; line-height: 1.45; color: var(--ink-primary);
  }
</style>
