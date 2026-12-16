<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import Building2 from "lucide-svelte/icons/building-2";
  import CheckCircle2 from "lucide-svelte/icons/check-circle-2";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Badge from "@/components/ui/Badge.svelte";
  import type { PolicyPrescription } from "@/lib/policy-types";

  interface Props {
    policy: PolicyPrescription;
  }

  let { policy }: Props = $props();
</script>

<article id={policy.id.toLowerCase()} class="policy-card">
  <header class="policy-card-head">
    <div>
      <div style="display: flex; align-items: center; gap: 0.45rem; flex-wrap: wrap; margin-bottom: 0.35rem">
        {#if policy.priority_rank <= 2}
          <Badge tone="warn">{policy.urgency_label}</Badge>
        {:else}
          <span style="font-size: 0.76rem; font-weight: 700; color: var(--brand-teal)">{policy.urgency_label}</span>
        {/if}
        <span class="mono" style="font-size: 0.76rem; color: var(--ink-muted)">{policy.id}</span>
        <span style="font-size: 0.78rem; color: var(--ink-muted)">· {policy.fiscal_intensity}</span>
      </div>
      <h2 style="margin: 0; font-size: 1.24rem; font-family: var(--font-serif)">{policy.title}</h2>
    </div>
    <div style="text-align: right; font-size: 0.8rem; color: var(--ink-secondary)">
      <div style="display: inline-flex; align-items: center; gap: 0.3rem; font-weight: 700; color: var(--brand-teal)">
        <Building2 size={14} />
        <span>{policy.lead_opd}</span>
      </div>
      <div style="margin-top: 0.15rem; color: var(--ink-muted)">
        Mitra: {policy.partner_opds.join(" · ")}
      </div>
    </div>
  </header>

  <div style="line-height: 1.56; color: var(--ink-primary)">
    <p style="margin: 0 0 0.45rem"><strong>Kenyataan warga:</strong> {policy.plain_problem}</p>
    <p style="margin: 0; color: var(--ink-secondary); font-size: 0.91rem">
      <strong>Sumbatan utama:</strong> {policy.root_cause}
    </p>
  </div>

  <div class="policy-action-grid">
    <div class="policy-horizon-box is-quick">
      <strong style="font-size: 0.85rem; color: var(--status-ok)">Langkah Cepat 90 Hari (Kewenangan Saat Ini)</strong>
      <ul>
        {#each policy.quick_wins_90d as step (step)}
          <li>{step}</li>
        {/each}
      </ul>
    </div>
    <div class="policy-horizon-box is-struct">
      <strong style="font-size: 0.85rem; color: var(--brand-teal)">Penguatan 12 Bulan (RKPD / APBD / RKP Desa)</strong>
      <ul>
        {#each policy.structural_12m as step (step)}
          <li>{step}</li>
        {/each}
      </ul>
    </div>
  </div>

  <div class="policy-toc-strip" aria-label="Alur Perubahan Kebijakan">
    <div class="policy-toc-step">
      <span>1. Aksi Utama</span>
      {policy.theory_of_change.action_input}
    </div>
    <div class="policy-toc-step">
      <span>2. Hasil Langsung</span>
      {policy.theory_of_change.immediate_output}
    </div>
    <div class="policy-toc-step">
      <span>3. Dampak Bagi Warga</span>
      {policy.theory_of_change.citizen_outcome}
    </div>
  </div>

  <div style="display: flex; align-items: flex-start; gap: 0.45rem; font-size: 0.86rem; color: var(--ink-primary)">
    <CheckCircle2 size={16} style="color: var(--status-ok); flex-shrink: 0; margin-top: 2px" />
    <span><strong>Ukuran keberhasilan:</strong> {policy.success_metric}</span>
  </div>

  <div class="policy-guardrail-box">
    <ShieldAlert size={14} style="vertical-align: -2px; margin-right: 0.3rem; color: var(--accent-clay)" />
    {policy.honesty_guardrail}
  </div>

  <div class="policy-evidence-links">
    <span style="font-size: 0.78rem; font-weight: 700; color: var(--ink-muted)">Lihat bukti grafik:</span>
    {#each policy.evidence_charts as ch (ch.chart_number)}
      <Link href={`/kesejahteraan?tampilan=grafik&topik=${ch.topic}`} class="policy-chip-link">
        <span>Grafik #{ch.chart_number} · {ch.label}</span>
      </Link>
    {/each}
  </div>

  <footer class="data-source-footer">
    <strong>Sumber:</strong> {policy.source_citation}
  </footer>
</article>
