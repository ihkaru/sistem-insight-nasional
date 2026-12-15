<script lang="ts">
  import { onMount } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import Activity from "lucide-svelte/icons/activity";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import Building2 from "lucide-svelte/icons/building-2";
  import Compass from "lucide-svelte/icons/compass";
  import Globe2 from "lucide-svelte/icons/globe-2";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Presentation from "lucide-svelte/icons/presentation";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Target from "lucide-svelte/icons/target";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import ViewModeToggle from "@/components/ui/ViewModeToggle.svelte";
  import GrowthKpiGrid from "@/components/growth/GrowthKpiGrid.svelte";
  import GrowthQualityCharts from "@/components/growth/GrowthQualityCharts.svelte";
  import GrowthQualityPresenter from "@/components/growth/GrowthQualityPresenter.svelte";
  import GrowthRulesAndLeaks from "@/components/growth/GrowthRulesAndLeaks.svelte";
  import ExternalSignalsPanel from "@/components/growth/ExternalSignalsPanel.svelte";
  import MacroTarget2030Panel from "@/components/growth/MacroTarget2030Panel.svelte";
  import { withViewTransition } from "@/lib/presentation-motion";
  import type { GrowthQualityReport } from "@/lib/growth-quality-types";

  interface Props {
    report: GrowthQualityReport;
  }

  let { report }: Props = $props();
  // Default langsung Kab. Mempawah agar rapat daerah 0 klik tambahan; 1 klik pindah ke Nasional
  let scope = $state<"mempawah" | "indonesia">("mempawah");
  let mode = $state<"page" | "paparan">("page");
  let currentSlide = $state(0);
  let audienceOnly = $state(false);

  const slideCount = $derived(
    6 + (report.macro_targets_2030 ? 1 : 0) + (report.external_signals ? 1 : 0)
  );

  function syncUrl(nextMode: "page" | "paparan", slideIdx = currentSlide) {
    if (typeof window === "undefined") return;
    const url = new URL(window.location.href);
    if (nextMode === "paparan") {
      url.searchParams.set("mode", "paparan");
      url.hash = `#slide-${slideIdx + 1}`;
    } else {
      url.searchParams.delete("mode");
      url.searchParams.delete("audiens");
      url.hash = "";
    }
    window.history.replaceState(window.history.state, "", url.pathname + url.search + url.hash);
  }

  function enterPresentation(startIdx?: number) {
    const resolvedIdx = startIdx ?? (scope === "mempawah" ? 1 : 0);
    withViewTransition(() => {
      currentSlide = resolvedIdx;
      mode = "paparan";
      syncUrl("paparan", resolvedIdx);
    });
  }

  function exitPresentation() {
    withViewTransition(() => {
      mode = "page";
      syncUrl("page");
    });
  }

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    const q = params.get("lokus") ?? params.get("wilayah");
    const t = params.get("tampilan");
    if (q === "indonesia" || q === "nasional" || q === "0000") {
      scope = "indonesia";
    } else if (q === "mempawah" || q === "6104" || q === "6102" || t === "target2030") {
      scope = "mempawah";
    }
    if (params.get("audiens") === "1") audienceOnly = true;
    if (params.get("mode") === "paparan" || params.get("mode") === "deck") {
      mode = "paparan";
      const m = window.location.hash.match(/^#slide-(\d+)$/);
      if (m) {
        const parsed = Number.parseInt(m[1], 10) - 1;
        if (parsed >= 0 && parsed < slideCount) currentSlide = parsed;
      }
      return;
    }
    if (t === "target2030" || q === "target2030") {
      window.setTimeout(() => {
        document.getElementById("gq-target-2030")?.scrollIntoView({ behavior: "smooth", block: "start" });
      }, 80);
    }
  });

  const activeScope = $derived<"indonesia" | "mempawah">(scope);
  const active = $derived(activeScope === "indonesia" ? report.indonesia : report.mempawah);
</script>

<svelte:head>
  <title>
    {mode === "paparan"
      ? "Paparan · Kualitas Pertumbuhan Ekonomi · Sistem Insight Nasional"
      : "Kualitas Pertumbuhan Ekonomi · Indonesia & Kab. Mempawah · Sistem Insight Nasional"}
  </title>
</svelte:head>

{#if mode === "paparan"}
  <GrowthQualityPresenter
    {report}
    current={currentSlide}
    {audienceOnly}
    onChangeIndex={(idx) => { currentSlide = idx; syncUrl("paparan", idx); }}
    onExit={exitPresentation}
  />
{:else}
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
        <div style="display: flex; flex-direction: column; gap: 0.5rem; align-items: flex-end; flex-shrink: 0">
          <ViewModeToggle
            readLabel="Gulir Halaman"
            {slideCount}
            activeMode="read"
            onEnterPaparan={() => enterPresentation()}
          />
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
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Pilih Wilayah Analisis Kualitas Pertumbuhan">
        <button
          type="button"
          class="calm-tab"
          class:is-active={scope === "mempawah"}
          onclick={() => (scope = "mempawah")}
        >
          <Building2 size={14} />
          <span>1. Kab. Mempawah (Langsung)</span>
        </button>
        <button
          type="button"
          class="calm-tab"
          class:is-active={scope === "indonesia"}
          onclick={() => (scope = "indonesia")}
        >
          <Globe2 size={14} />
          <span>2. Seluruh Indonesia (Nasional)</span>
        </button>
      </div>
    </section>

    <nav class="quick-jump-bar" aria-label="Lompat cepat kualitas pertumbuhan">
      <a href="#gq-ringkasan" class="quick-jump-link"><span>Ringkasan</span></a>
      <a href="#gq-grafik" class="quick-jump-link"><span>Grafik Utama</span></a>
      {#if activeScope === "mempawah" && report.macro_targets_2030}
        <a href="#gq-target-2030" class="quick-jump-link"><Target size={13} /><span>Target 2030</span></a>
      {/if}
      {#if report.external_signals}
        <a href="#gq-eksternal" class="quick-jump-link"><span>Kurs &amp; Komoditas</span></a>
      {/if}
      <a href="#gq-fiskal" class="quick-jump-link"><span>4 Titik Bocor</span></a>
      <button type="button" class="quick-jump-link is-primary" onclick={() => enterPresentation()}>
        <Presentation size={13} /><span>Paparan ({slideCount})</span>
      </button>
    </nav>

    <section id="gq-ringkasan" class="welfare-verdict scroll-anchor" aria-label="Ringkasan Kualitas Pertumbuhan Wilayah">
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

      <GrowthKpiGrid kpis={active.kpis} />

      <div id="gq-grafik" class="scroll-anchor">
        <GrowthQualityCharts scope={activeScope} indonesia={report.indonesia} mempawah={report.mempawah} />
      </div>

      {#if activeScope === "mempawah" && report.macro_targets_2030}
        <div id="gq-target-2030" class="scroll-anchor">
          <MacroTarget2030Panel tracker={report.macro_targets_2030} />
        </div>
      {/if}

      {#if report.external_signals}
        <div id="gq-eksternal" class="scroll-anchor">
          <ExternalSignalsPanel signals={report.external_signals} />
        </div>
      {/if}

      <div id="gq-fiskal" class="scroll-anchor">
        <GrowthRulesAndLeaks
          scope={activeScope}
          rules={report.four_structural_rules}
          leaks={report.four_fiscal_leaks}
          channels={report.two_channels}
        />
      </div>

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
{/if}

<style>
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
