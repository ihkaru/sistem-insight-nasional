<script lang="ts">
  import { onMount } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import Activity from "lucide-svelte/icons/activity";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import Building2 from "lucide-svelte/icons/building-2";
  import Compass from "lucide-svelte/icons/compass";
  import Globe2 from "lucide-svelte/icons/globe-2";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Target from "lucide-svelte/icons/target";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import GrowthQualityCharts from "@/components/growth/GrowthQualityCharts.svelte";
  import GrowthRulesAndLeaks from "@/components/growth/GrowthRulesAndLeaks.svelte";
  import ExternalSignalsPanel from "@/components/growth/ExternalSignalsPanel.svelte";
  import MacroTarget2030Panel from "@/components/growth/MacroTarget2030Panel.svelte";
  import type { GrowthQualityReport } from "@/lib/growth-quality-types";

  interface Props {
    report: GrowthQualityReport;
  }

  let { report }: Props = $props();
  // Default Nasional (Indonesia) dulu, kemudian switcher ke Kab. Mempawah & Target Makro 2030
  let scope = $state<"indonesia" | "mempawah" | "target2030">("indonesia");

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    const q = params.get("lokus") ?? params.get("wilayah");
    const t = params.get("tampilan");
    if (t === "target2030" || q === "target2030") {
      scope = "target2030";
    } else if (q === "mempawah" || q === "6104" || q === "6102") {
      scope = "mempawah";
    }
  });

  const activeScope = $derived<"indonesia" | "mempawah">(
    scope === "indonesia" ? "indonesia" : "mempawah"
  );
  const active = $derived(activeScope === "indonesia" ? report.indonesia : report.mempawah);
</script>

<AppShell
  title="Kualitas Pertumbuhan Ekonomi · Indonesia & Kab. Mempawah · Sistem Insight Nasional"
  activePath="/kualitas-pertumbuhan"
  wide={true}
>
  <main class="container" style="max-width: 1240px">
    <section class="calm-hero" style="margin-bottom: 1rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">{report.core_thesis.kicker}</span>
          <h1 style="margin: 0.25rem 0 0.4rem; font-size: 1.62rem">
            {report.core_thesis.title}
          </h1>
          <p style="margin: 0; max-width: 82ch; color: var(--ink-muted)">
            {report.core_thesis.summary}
          </p>
        </div>
        <div class="calm-meta-bar" style="margin-top: 0">
          <Badge tone="ok"><Activity size={12} /> <span>Nasional → Kabupaten</span></Badge>
          <Badge tone={report.data_source_mode === "postgresql_live" ? "ok" : "neutral"}>
            <span>
              {report.data_source_mode === "postgresql_live"
                ? `PostgreSQL Live (${report.pg_rows_hydrated ?? 0} seri)`
                : "Data BPS RI · Kemenkeu · DJPK"}
            </span>
          </Badge>
        </div>
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Pilih Wilayah Analisis Kualitas Pertumbuhan">
        <button
          type="button"
          class="calm-tab"
          class:is-active={scope === "indonesia"}
          onclick={() => (scope = "indonesia")}
        >
          <Globe2 size={14} />
          <span>1. Seluruh Indonesia (Nasional)</span>
        </button>
        <button
          type="button"
          class="calm-tab"
          class:is-active={scope === "mempawah"}
          onclick={() => (scope = "mempawah")}
        >
          <Building2 size={14} />
          <span>2. Kab. Mempawah (Kasus Proyek Besar)</span>
        </button>
        {#if report.macro_targets_2030}
          <button
            type="button"
            class="calm-tab"
            class:is-active={scope === "target2030"}
            onclick={() => (scope = "target2030")}
          >
            <Target size={14} />
            <span>3. Target Makro Mempawah 2030</span>
          </button>
        {/if}
        <Link href="/kesejahteraan" class="calm-tab">
          <HeartPulse size={14} />
          <span>Dashboard 5+1</span>
        </Link>
        <Link href="/kebijakan" class="calm-tab">
          <Compass size={14} />
          <span>5 Resep Kebijakan</span>
        </Link>
      </div>
    </section>

    {#if scope === "target2030" && report.macro_targets_2030}
      <MacroTarget2030Panel tracker={report.macro_targets_2030} />
    {:else}
      <section class="welfare-verdict" aria-label="Ringkasan Kualitas Pertumbuhan Wilayah">
        <div style="display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.35rem; flex-wrap: wrap">
          <Badge tone="warn">
            <ShieldAlert size={12} />
            <span>{active.verdict_badge}</span>
          </Badge>
          <span style="font-size: 0.82rem; color: var(--ink-muted)">{active.scope_name}</span>
        </div>
        <h2 style="margin: 0 0 0.35rem; font-size: 1.22rem">{active.verdict_title}</h2>
        <p style="margin: 0 0 0.55rem; color: var(--ink-secondary)">{active.verdict_summary}</p>
        <p style="margin: 0; font-size: 0.86rem; color: var(--ink-muted)">
          <strong>Prinsip baca:</strong> {report.core_thesis.key_principle}
        </p>
      </section>

      <section class="gq-kpi-grid" aria-label="Empat Sinyal Utama Kualitas Pertumbuhan">
        {#each active.kpis as kpi (kpi.label)}
          <article class="card gq-kpi-card">
            <div style="display: flex; justify-content: space-between; gap: 0.4rem; align-items: center">
              <span class="gq-kpi-label">{kpi.label}</span>
              <Badge tone={kpi.tone === "alert" ? "warn" : "neutral"}>{kpi.period}</Badge>
            </div>
            <strong class="gq-kpi-val">{kpi.value}</strong>
            <p class="gq-kpi-note">{kpi.note}</p>
            <span class="gq-kpi-src">Sumber: {kpi.source}</span>
          </article>
        {/each}
      </section>

      <GrowthQualityCharts scope={activeScope} indonesia={report.indonesia} mempawah={report.mempawah} />

      {#if activeScope === "mempawah" && report.macro_targets_2030}
        <MacroTarget2030Panel tracker={report.macro_targets_2030} />
      {/if}

      {#if report.external_signals}
        <ExternalSignalsPanel signals={report.external_signals} />
      {/if}

      <GrowthRulesAndLeaks
        scope={activeScope}
        rules={report.four_structural_rules}
        leaks={report.four_fiscal_leaks}
        channels={report.two_channels}
      />
    {/if}

    {#if activeScope === "mempawah"}
      <section class="card gq-action-box" aria-label="Langkah Koreksi Lokal Mempawah">
        <h2 style="margin: 0 0 0.5rem; font-size: 1.08rem">
          Langkah Agar Pertumbuhan Ekonomi Lebih Terasa di Kabupaten Mempawah
        </h2>
        <ol class="gq-list">
          {#each report.mempawah.local_countermeasures as item (item)}
            <li>{item}</li>
          {/each}
        </ol>
        <div style="display: flex; gap: 0.6rem; flex-wrap: wrap; margin-top: 0.75rem">
          <Link href="/kebijakan" class="btn btn-primary btn-compact">
            <Compass size={14} />
            <span>Buka 5 Resep Kebijakan 90 Hari</span>
            <ArrowRight size={14} />
          </Link>
          <Link href="/kesejahteraan" class="btn btn-quiet btn-compact">
            <HeartPulse size={14} />
            <span>Eksplorasi 26 Grafik Dashboard 5+1</span>
          </Link>
        </div>
      </section>
    {:else}
      <section class="card gq-action-box" aria-label="Lanjut ke Studi Kasus Daerah">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.75rem; flex-wrap: wrap">
          <div>
            <strong>Ingin melihat bagaimana 4 titik kebocoran fiskal nasional bekerja di tingkat kabupaten?</strong>
            <p style="margin: 0.2rem 0 0; font-size: 0.88rem; color: var(--ink-muted)">
              Bandingkan pola nasional dengan studi kasus nyata Kab. Mempawah (PDRB +8,24%, PAD 16,66%, Belanja Modal 7,91%, &amp; Informalitas 57,39%).
            </p>
          </div>
          <button type="button" class="btn btn-primary btn-compact" onclick={() => (scope = "mempawah")}>
            <Building2 size={14} />
            <span>Buka Versi Kab. Mempawah</span>
            <ArrowRight size={14} />
          </button>
        </div>
      </section>
    {/if}
  </main>
</AppShell>

<style>
  .gq-kpi-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(255px, 1fr));
    gap: 0.85rem;
    margin: 1rem 0 1.25rem;
  }
  .gq-kpi-card {
    padding: 0.9rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  .gq-kpi-label {
    font-size: 0.78rem;
    font-weight: 700;
    color: var(--ink-muted);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }
  .gq-kpi-val {
    font-size: 1.08rem;
    color: var(--ink);
  }
  .gq-kpi-note {
    margin: 0;
    font-size: 0.84rem;
    line-height: 1.45;
    color: var(--ink-secondary);
  }
  .gq-kpi-src {
    margin-top: auto;
    font-size: 0.74rem;
    color: var(--ink-muted);
  }
  .gq-action-box {
    margin: 1.5rem 0 2rem;
    padding: 1.1rem 1.25rem;
  }
  .gq-list {
    margin: 0;
    padding-left: 1.25rem;
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
    font-size: 0.9rem;
    line-height: 1.5;
  }
</style>
