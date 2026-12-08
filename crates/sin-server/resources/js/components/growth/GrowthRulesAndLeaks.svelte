<script lang="ts">
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import ArrowRightLeft from "lucide-svelte/icons/arrow-right-left";
  import Scale from "lucide-svelte/icons/scale";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Badge from "@/components/ui/Badge.svelte";
  import type {
    FiscalLeakStage,
    StructuralRuleCard,
    TransmissionChannelCard,
  } from "@/lib/growth-quality-types";

  interface Props {
    scope: "indonesia" | "mempawah";
    rules: StructuralRuleCard[];
    leaks: FiscalLeakStage[];
    channels: TransmissionChannelCard[];
  }

  let { scope, rules, leaks, channels }: Props = $props();
</script>

<section class="gq-section" aria-label="Dua Jalur Manfaat Ekonomi ke Warga">
  <div class="gq-head">
    <ArrowRightLeft size={16} />
    <h2>Dua Jalur Manfaat Ekonomi ke Warga: Mengapa Kualitas Pertumbuhan Lebih Menentukan</h2>
  </div>
  <div class="gq-grid-2">
    {#each channels as ch (ch.id)}
      <article class="card gq-card">
        <div class="gq-card-top">
          <h3>{ch.name}</h3>
          <Badge tone={ch.tone === "ok" ? "ok" : "warn"}>{ch.speed_badge}</Badge>
        </div>
        <p class="gq-body">{ch.how_it_works}</p>
        <p class="gq-body"><strong>Implikasi kesejahteraan:</strong> {ch.why_it_works}</p>
        <div class="gq-proof-box">
          <span class="gq-proof-label">
            {scope === "indonesia" ? "Posisi Indonesia (Nasional)" : "Posisi Kab. Mempawah"}
          </span>
          <p>{scope === "indonesia" ? ch.indonesia_status : ch.mempawah_status}</p>
        </div>
      </article>
    {/each}
  </div>
</section>

<section class="gq-section" aria-label="Empat Titik Kebocoran Rantai Fiskal">
  <div class="gq-head">
    <AlertTriangle size={16} />
    <h2>Bedah 4 Titik Kebocoran: Usaha Besar → Pajak → APBN/APBD → Rakyat Kecil</h2>
  </div>
  <div class="gq-grid-2">
    {#each leaks as leak (leak.id)}
      <article class="card gq-card">
        <div class="gq-card-top">
          <h3>{leak.stage}</h3>
          <Badge tone={leak.severity === "kritis" ? "warn" : "neutral"}>
            Risiko {leak.severity}
          </Badge>
        </div>
        <p class="gq-muted"><strong>Asumsi teoretis:</strong> {leak.assumption}</p>
        <p class="gq-body"><strong>Realitas fiskal Indonesia:</strong> {leak.reality}</p>
        <div class="gq-proof-box">
          <span class="gq-proof-label">
            {scope === "indonesia" ? "Bukti Empiris Nasional" : "Bukti Empiris Kab. Mempawah"}
          </span>
          <p>{scope === "indonesia" ? leak.indonesia_evidence : leak.mempawah_evidence}</p>
        </div>
        <p class="gq-source">Sumber: {leak.source}</p>
      </article>
    {/each}
  </div>
</section>

<section class="gq-section" aria-label="Empat Aturan Main Struktural">
  <div class="gq-head">
    <Scale size={16} />
    <h2>4 Aturan Main Struktural yang Mengunci Pemerintah pada Target Pertumbuhan</h2>
  </div>
  <div class="gq-grid-2">
    {#each rules as rule (rule.id)}
      <article class="card gq-card">
        <div class="gq-card-top">
          <h3>{rule.title}</h3>
          <Badge tone="neutral"><ShieldCheck size={12} /> <span>{rule.code}</span></Badge>
        </div>
        <p class="gq-body">{rule.mechanism}</p>
        <div class="gq-proof-box">
          <span class="gq-proof-label">
            {scope === "indonesia" ? "Data Aktual Indonesia" : "Dampak Nyata ke Kab. Mempawah"}
          </span>
          <p>{scope === "indonesia" ? rule.indonesia_proof : rule.mempawah_proof}</p>
        </div>
        <p class="gq-source">Sumber: {rule.source}</p>
      </article>
    {/each}
  </div>
</section>

<style>
  .gq-section {
    margin-top: 1.5rem;
  }
  .gq-head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
    color: var(--ink-primary);
  }
  .gq-head h2 {
    margin: 0;
    font-size: 1.15rem;
  }
  .gq-grid-2 {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 310px), 1fr));
    gap: 0.9rem;
  }
  .gq-card {
    padding: 1rem 1.1rem;
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
    min-width: 0;
  }
  .gq-card-top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 0.5rem;
    flex-wrap: wrap;
  }
  .gq-card-top h3 {
    margin: 0;
    font-size: 0.98rem;
    line-height: 1.35;
  }
  .gq-body,
  .gq-muted {
    margin: 0;
    font-size: 0.87rem;
    line-height: 1.5;
  }
  .gq-muted {
    color: var(--ink-muted);
  }
  .gq-proof-box {
    background: var(--bg-subtle);
    border-left: 3px solid var(--brand-teal);
    padding: 0.55rem 0.75rem;
    border-radius: 6px;
  }
  .gq-proof-box p {
    margin: 0.2rem 0 0;
    font-size: 0.85rem;
    line-height: 1.45;
  }
  .gq-proof-label {
    font-size: 0.74rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--brand-teal);
  }
  .gq-source {
    margin: 0.1rem 0 0;
    font-size: 0.76rem;
    color: var(--ink-muted);
  }
</style>
