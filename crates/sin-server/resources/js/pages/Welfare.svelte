<script lang="ts">
  import { onMount } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import BarChart3 from "lucide-svelte/icons/bar-chart-3";
  import Compass from "lucide-svelte/icons/compass";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Database from "lucide-svelte/icons/database";
  import MapPin from "lucide-svelte/icons/map-pin";
  import Target from "lucide-svelte/icons/target";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import ViewModeToggle from "@/components/ui/ViewModeToggle.svelte";
  import MacroTarget2030Panel from "@/components/growth/MacroTarget2030Panel.svelte";
  import WelfareVisualGallery from "@/components/welfare/WelfareVisualGallery.svelte";
  import WelfareMicroPubGallery from "@/components/welfare/WelfareMicroPubGallery.svelte";
  import WelfareLongTrendGallery from "@/components/welfare/WelfareLongTrendGallery.svelte";
  import WelfareMeterGrid from "@/components/welfare/WelfareMeterGrid.svelte";
  import WelfareEnclavePanel from "@/components/welfare/WelfareEnclavePanel.svelte";
  import DtsenDesil1Panel from "@/components/welfare/DtsenDesil1Panel.svelte";
  import WelfareExternalPressurePanel from "@/components/welfare/WelfareExternalPressurePanel.svelte";
  import WelfareTrapsAndGaps from "@/components/welfare/WelfareTrapsAndGaps.svelte";
  import WelfarePresenter from "@/components/welfare/WelfarePresenter.svelte";
  import { withViewTransition } from "@/lib/presentation-motion";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
  }

  let { report }: Props = $props();
  let activeTab = $state<"summary" | "target2030" | "dtsen" | "charts" | "alert" | "all">("summary");
  let chartTopic = $state<"semua" | "enklave" | "dompet" | "kerja" | "desa_umkm" | "lingkungan">("semua");
  let mode = $state<"page" | "paparan">("page");
  let currentSlide = $state(0);
  let audienceOnly = $state(false);

  const slideCount = $derived(
    4 + (report.macro_targets_2030 ? 1 : 0) + (report.dtsen_live ? 1 : 0) + (report.external_pressure_live ? 1 : 0)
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

  function enterPresentation() {
    let startIdx = 0;
    if (activeTab === "target2030" && report.macro_targets_2030) startIdx = 2;
    else if (activeTab === "dtsen" && report.dtsen_live) startIdx = report.macro_targets_2030 ? 3 : 2;
    withViewTransition(() => {
      currentSlide = startIdx;
      mode = "paparan";
      syncUrl("paparan", startIdx);
    });
  }

  function exitPresentation() {
    withViewTransition(() => {
      mode = "page";
      syncUrl("page");
    });
  }

  const topicFilters: { id: typeof chartTopic; label: string }[] = [
    { id: "semua", label: "Semua 26 Grafik" },
    { id: "enklave", label: "Ekonomi vs Belanja Warga (3)" },
    { id: "dompet", label: "Dompet, Pangan, & Gizi (7)" },
    { id: "kerja", label: "Kerja & Upah (5)" },
    { id: "desa_umkm", label: "Desa, UMKM, & APBDesa (8)" },
    { id: "lingkungan", label: "Kemiskinan & Lingkungan (3)" },
  ];

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    const t = params.get("tampilan");
    const tp = params.get("topik");
    if (t === "grafik" || t === "charts") activeTab = "charts";
    else if (t === "target2030" || t === "target") activeTab = "target2030";
    else if (t === "dtsen" || t === "desil1") activeTab = "dtsen";
    else if (t === "lengkap" || t === "all") activeTab = "all";
    else if (t === "waspada" || t === "alert") activeTab = "alert";
    if (tp && topicFilters.some((f) => f.id === tp)) {
      chartTopic = tp as typeof chartTopic;
      if (!t) activeTab = "charts";
    }
    if (params.get("audiens") === "1") audienceOnly = true;
    if (params.get("mode") === "paparan" || params.get("mode") === "deck") {
      mode = "paparan";
      const m = window.location.hash.match(/^#slide-(\d+)$/);
      if (m) {
        const parsed = Number.parseInt(m[1], 10) - 1;
        if (parsed >= 0 && parsed < slideCount) currentSlide = parsed;
      }
    }
  });

  const visibleMeters = $derived(
    activeTab === "alert" ? report.meters.filter((m) => m.status === "alert") : report.meters
  );
</script>

<svelte:head>
  <title>
    {mode === "paparan"
      ? "Paparan · Dashboard 5+1 Kesejahteraan Warga · Sistem Insight Nasional"
      : "Dashboard 5+1 Kesejahteraan Warga · Sistem Insight Nasional"}
  </title>
</svelte:head>

{#if mode === "paparan"}
  <WelfarePresenter
    {report}
    current={currentSlide}
    {audienceOnly}
    onChangeIndex={(idx) => { currentSlide = idx; syncUrl("paparan", idx); }}
    onExit={exitPresentation}
  />
{:else}
<AppShell title="Dashboard 5+1 Kesejahteraan Warga · Sistem Insight Nasional" activePath="/kesejahteraan" wide={true}>
  <main class="container" style="max-width: 1240px">
    <section class="calm-hero" style="margin-bottom: 1rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">Evaluasi Kesejahteraan Warga &amp; Pemerataan Ekonomi · {report.ref_area_name}</span>
          <h1 style="margin: 0.25rem 0 0.35rem; font-size: 1.65rem">
            Dashboard 5+1: Mengukur Isi Dompet Warga, Bukan Sekadar Output PDRB
          </h1>
          <p style="margin: 0; max-width: 78ch; color: var(--ink-muted)">
            {report.provenance_note}
          </p>
        </div>
        <div style="display: flex; flex-direction: column; gap: 0.5rem; align-items: flex-end; flex-shrink: 0">
          <ViewModeToggle
            readLabel="Mode Halaman"
            {slideCount}
            activeMode="read"
            onEnterPaparan={enterPresentation}
          />
          <div class="calm-meta-bar" style="margin-top: 0">
            <Badge tone="ok"><HeartPulse size={12} /> <span>{report.available_count} Data Resmi Aktif</span></Badge>
            <Badge tone="neutral"><BarChart3 size={12} /> <span>26 Grafik Visual</span></Badge>
            <Badge tone="warn"><Database size={12} /> <span>{report.gap_count} Celah Peta Jalan</span></Badge>
          </div>
        </div>
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Pilih Tampilan Dashboard 5+1">
        <button type="button" class="calm-tab" class:is-active={activeTab === "summary"} onclick={() => (activeTab = "summary")}>
          <span>Ringkasan 6 Meteran</span>
        </button>
        {#if report.macro_targets_2030}
          <button type="button" class="calm-tab" class:is-active={activeTab === "target2030"} onclick={() => (activeTab = "target2030")}>
            <Target size={14} />
            <span>Target Makro 2030 (6)</span>
          </button>
        {/if}
        {#if report.dtsen_live}
          <button type="button" class="calm-tab" class:is-active={activeTab === "dtsen"} onclick={() => (activeTab = "dtsen")}>
            <MapPin size={14} />
            <span>Peta Desil 1 ({report.dtsen_live.villages_covered} Desa)</span>
          </button>
        {/if}
        <button type="button" class="calm-tab" class:is-active={activeTab === "charts"} onclick={() => (activeTab = "charts")}>
          <BarChart3 size={14} />
          <span>Eksplorasi 26 Grafik</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "alert"} onclick={() => (activeTab = "alert")}>
          <AlertTriangle size={14} />
          <span>Sinyal Waspada</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "all"} onclick={() => (activeTab = "all")}>
          <span>Semua Sekaligus</span>
        </button>
        <Link href="/kebijakan" class="calm-tab">
          <Compass size={14} />
          <span>5 Resep Kebijakan</span>
        </Link>
      </div>
    </section>

    <section class="policy-bridge-banner" aria-label="Jembatan ke Ringkasan Kebijakan">
      <div>
        <strong>Terlalu banyak angka untuk rapat? Mulai dari keputusan, bukan dari 26 grafik.</strong>
        <p style="margin: 0.2rem 0 0; font-size: 0.88rem; color: var(--ink-secondary)">
          Kami sudah menyaring {report.available_count} seri data ini menjadi 5 resep kebijakan berbahasa warga — lengkap dengan penanggung jawab OPD, langkah cepat 90 hari, dan mode paparan 15 menit.
        </p>
      </div>
      <div style="display: flex; gap: 0.5rem; flex-wrap: wrap; flex-shrink: 0">
        <Link href="/kebijakan" class="btn btn-primary btn-compact">
          <Compass size={14} />
          <span>Buka 5 Resep Kebijakan</span>
          <ArrowRight size={14} />
        </Link>
      </div>
    </section>

    <section class="welfare-verdict" aria-label="Vonis Keterkaitan PDRB dan Kesejahteraan">
      <div style="display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.35rem; flex-wrap: wrap">
        <Badge tone="warn">
          <AlertTriangle size={12} />
          <span>{report.headline_verdict.status_label}</span>
        </Badge>
        <h2 style="margin: 0; font-size: 1.16rem">{report.headline_verdict.title}</h2>
      </div>
      <p style="margin: 0; line-height: 1.52; color: var(--ink-primary)">
        {report.headline_verdict.summary}
      </p>
      <div class="welfare-verdict-rule">
        <strong>{report.headline_verdict.decision_rule}</strong>
      </div>
    </section>

    {#if activeTab === "summary" || activeTab === "alert"}
      <WelfareMeterGrid meters={visibleMeters} />
      {#if report.external_pressure_live}
        <WelfareExternalPressurePanel pressure={report.external_pressure_live} />
      {/if}
      {#if activeTab === "summary" && report.dtsen_live}
        <DtsenDesil1Panel dtsen={report.dtsen_live} />
      {/if}
    {/if}

    {#if activeTab === "target2030" && report.macro_targets_2030}
      <MacroTarget2030Panel tracker={report.macro_targets_2030} />
    {/if}

    {#if activeTab === "dtsen" && report.dtsen_live}
      <DtsenDesil1Panel dtsen={report.dtsen_live} />
    {/if}

    {#if activeTab === "all" || activeTab === "charts"}
      <div class="welfare-topic-bar" role="group" aria-label="Saring grafik menurut topik">
        <span class="welfare-topic-label">Saring 26 Grafik per Topik:</span>
        {#each topicFilters as f (f.id)}
          <button
            type="button"
            class="calm-tab"
            class:is-active={chartTopic === f.id}
            onclick={() => (chartTopic = f.id)}
          >
            <span>{f.label}</span>
          </button>
        {/each}
      </div>
      <WelfareVisualGallery {report} topic={chartTopic} />
      <WelfareMicroPubGallery {report} topic={chartTopic} />
      <WelfareLongTrendGallery {report} topic={chartTopic} />
    {/if}

    {#if activeTab === "all"}
      {#if report.macro_targets_2030}
        <MacroTarget2030Panel tracker={report.macro_targets_2030} />
      {/if}
      <WelfareMeterGrid meters={visibleMeters} />
      {#if report.external_pressure_live}
        <WelfareExternalPressurePanel pressure={report.external_pressure_live} />
      {/if}
      {#if report.dtsen_live}
        <DtsenDesil1Panel dtsen={report.dtsen_live} />
      {/if}
    {/if}

    {#if activeTab === "all" || activeTab === "charts"}
      <WelfareEnclavePanel
        enclaveSeries={report.enclave_series}
        villageDisparity={report.village_disparity}
        pbjtComparison={report.pbjt_comparison}
      />
    {/if}

    <WelfareTrapsAndGaps traps={report.traps} gaps={report.roadmap_gaps} />
  </main>
</AppShell>
{/if}
