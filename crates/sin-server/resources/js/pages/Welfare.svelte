<script lang="ts">
  import { onMount, tick } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import BarChart3 from "lucide-svelte/icons/bar-chart-3";
  import Compass from "lucide-svelte/icons/compass";
  import Database from "lucide-svelte/icons/database";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import HelpCircle from "lucide-svelte/icons/help-circle";
  import MapPin from "lucide-svelte/icons/map-pin";
  import Presentation from "lucide-svelte/icons/presentation";
  import Target from "lucide-svelte/icons/target";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import ViewModeToggle from "@/components/ui/ViewModeToggle.svelte";
  import MacroTarget2030Panel from "@/components/growth/MacroTarget2030Panel.svelte";
  import ExecutiveFaqStrip from "@/components/welfare/ExecutiveFaqStrip.svelte";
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
  let chartTopic = $state<"semua" | "enklave" | "dompet" | "kerja" | "desa_umkm" | "lingkungan">("semua");
  let chartsOpen = $state(false);
  let onlyAlertMeters = $state(false);
  let mode = $state<"page" | "paparan">("page");
  let currentSlide = $state(0);
  let audienceOnly = $state(false);

  const slideCount = $derived(
    6 +
      (report.macro_targets_2030 ? 1 : 0) +
      (report.dtsen_live ? 2 : 0) +
      (report.external_pressure_live ? 1 : 0)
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

  function enterPresentation(startIdx = 0) {
    const safeIdx = Math.max(0, Math.min(slideCount - 1, startIdx));
    withViewTransition(() => {
      currentSlide = safeIdx;
      mode = "paparan";
      syncUrl("paparan", safeIdx);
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
    if (t === "grafik" || t === "charts" || t === "lengkap" || t === "all") {
      chartsOpen = true;
    } else if (t === "waspada" || t === "alert") {
      onlyAlertMeters = true;
    }
    if (tp && topicFilters.some((f) => f.id === tp)) {
      chartTopic = tp as typeof chartTopic;
      chartsOpen = true;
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
    const targetAnchor =
      t === "dtsen" || t === "desil1"
        ? "peta-dtsen"
        : t === "target2030" || t === "target"
          ? "target-2030"
          : t === "grafik" || t === "charts" || tp
            ? "grafik-lengkap"
            : null;
    if (targetAnchor) {
      void tick().then(() => {
        document.getElementById(targetAnchor)?.scrollIntoView({ behavior: "smooth", block: "start" });
      });
    }
  });

  const visibleMeters = $derived(
    onlyAlertMeters ? report.meters.filter((m) => m.status === "alert") : report.meters
  );
</script>

<svelte:head>
  <title>
    {mode === "paparan"
      ? "Paparan · Dashboard 5+1 Kesejahteraan & DTSEN · Sistem Insight Nasional"
      : "Dashboard 5+1 Kesejahteraan & DTSEN · Sistem Insight Nasional"}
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
<AppShell title="Dashboard 5+1 Kesejahteraan & DTSEN · Sistem Insight Nasional" activePath="/kesejahteraan" wide={true}>
  <main class="container" style="max-width: 1240px">
    <section class="calm-hero" style="margin-bottom: 0.85rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">Alur Gulir Esensial · {report.ref_area_name}</span>
          <h1 style="margin: 0.2rem 0 0.35rem; font-size: 1.62rem">
            Kesejahteraan Warga, Peta DTSEN Desil 1, &amp; Jawaban Rapat Pimpinan
          </h1>
          <p style="margin: 0; max-width: 78ch; color: var(--ink-muted)">
            Tinggal gulir ke bawah untuk alur lengkap (Jawaban TPAK &amp; DTSEN → Peta Desil 1 → Target 2030 → 6 Meteran), atau klik <strong>Mode Paparan</strong> untuk slide horizontal penuh di layar rapat.
          </p>
        </div>
        <div style="display: flex; flex-direction: column; gap: 0.5rem; align-items: flex-end; flex-shrink: 0">
          <ViewModeToggle
            readLabel="Gulir Halaman"
            {slideCount}
            activeMode="read"
            onEnterPaparan={() => enterPresentation(0)}
          />
          <div class="calm-meta-bar" style="margin-top: 0">
            <Badge tone="ok"><HeartPulse size={12} /> <span>{report.available_count} Data Resmi Aktif</span></Badge>
            <Badge tone="warn"><Database size={12} /> <span>{report.gap_count} Celah Peta Jalan</span></Badge>
          </div>
        </div>
      </div>
    </section>

    <nav class="quick-jump-bar" aria-label="Lompat cepat bagian halaman">
      <a href="#tanya-jawab-rapat" class="quick-jump-link"><HelpCircle size={13} /><span>TPAK &amp; DTSEN</span></a>
      {#if report.dtsen_live}
        <a href="#peta-dtsen" class="quick-jump-link"><MapPin size={13} /><span>Peta Desil 1 ({report.dtsen_live.villages_covered} Desa)</span></a>
      {/if}
      {#if report.macro_targets_2030}
        <a href="#target-2030" class="quick-jump-link"><Target size={13} /><span>Target 2030</span></a>
      {/if}
      <a href="#enam-meteran" class="quick-jump-link"><HeartPulse size={13} /><span>6 Meteran</span></a>
      <a href="#grafik-lengkap" class="quick-jump-link" onclick={() => (chartsOpen = true)}>
        <BarChart3 size={13} /><span>26 Grafik</span>
      </a>
      <Link href="/kebijakan" class="quick-jump-link"><Compass size={13} /><span>5 Resep Kebijakan</span></Link>
      <button type="button" class="quick-jump-link is-primary" onclick={() => enterPresentation(0)}>
        <Presentation size={13} /><span>Paparan ({slideCount})</span>
      </button>
    </nav>

    <section class="welfare-verdict" aria-label="Vonis Keterkaitan PDRB dan Kesejahteraan">
      <div style="display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.35rem; flex-wrap: wrap">
        <Badge tone="warn">
          <AlertTriangle size={12} />
          <span>{report.headline_verdict.status_label}</span>
        </Badge>
        <h2 style="margin: 0; font-size: 1.16rem">{report.headline_verdict.title}</h2>
      </div>
      <p style="margin: 0; line-height: 1.52; color: var(--ink-primary)">{report.headline_verdict.summary}</p>
      <div class="welfare-verdict-rule"><strong>{report.headline_verdict.decision_rule}</strong></div>
    </section>

    <ExecutiveFaqStrip {report} onOpenFaqSlide={(idx) => enterPresentation(idx)} />

    {#if report.dtsen_live}
      <div id="peta-dtsen" class="scroll-anchor">
        <DtsenDesil1Panel dtsen={report.dtsen_live} />
      </div>
    {/if}

    {#if report.macro_targets_2030}
      <div id="target-2030" class="scroll-anchor">
        <MacroTarget2030Panel tracker={report.macro_targets_2030} />
      </div>
    {/if}

    <section id="enam-meteran" class="scroll-anchor" style="margin-top: 1.35rem" aria-label="Enam Meteran Kesejahteraan">
      <div style="display: flex; justify-content: space-between; align-items: center; gap: 0.6rem; flex-wrap: wrap">
        <div>
          <span class="kicker">6 Meteran Kesejahteraan Warga</span>
          <h2 style="margin: 0.15rem 0 0; font-size: 1.2rem">Ringkasan 5+1 Indikator Langsung di Dompet Warga</h2>
        </div>
        <div style="display: flex; gap: 0.4rem; flex-wrap: wrap">
          <button type="button" class="calm-tab" class:is-active={!onlyAlertMeters} onclick={() => (onlyAlertMeters = false)}>
            <span>Semua 6 Meteran</span>
          </button>
          <button type="button" class="calm-tab" class:is-active={onlyAlertMeters} onclick={() => (onlyAlertMeters = true)}>
            <AlertTriangle size={13} /><span>Hanya Sinyal Waspada</span>
          </button>
        </div>
      </div>
      <WelfareMeterGrid meters={visibleMeters} />
    </section>

    {#if report.external_pressure_live}
      <WelfareExternalPressurePanel pressure={report.external_pressure_live} />
    {/if}

    <details id="grafik-lengkap" class="team-drawer scroll-anchor" bind:open={chartsOpen}>
      <summary>
        <span>
          <strong>Eksplorasi 26 Grafik Historis Lengkap &amp; Analisis Mendalam</strong> — dibuka bila peserta rapat ingin memeriksa seri 15–18 tahun
        </span>
        <Badge tone="neutral"><BarChart3 size={12} /> <span>{chartsOpen ? "Tutup" : "Buka 26 Grafik"}</span></Badge>
      </summary>
      <div class="team-drawer-body">
        <div class="welfare-topic-bar" role="group" aria-label="Saring grafik menurut topik">
          <span class="welfare-topic-label">Saring Topik:</span>
          {#each topicFilters as f (f.id)}
            <button type="button" class="calm-tab" class:is-active={chartTopic === f.id} onclick={() => (chartTopic = f.id)}>
              <span>{f.label}</span>
            </button>
          {/each}
        </div>
        <WelfareVisualGallery {report} topic={chartTopic} />
        <WelfareMicroPubGallery {report} topic={chartTopic} />
        <WelfareLongTrendGallery {report} topic={chartTopic} />
        <WelfareEnclavePanel
          enclaveSeries={report.enclave_series}
          villageDisparity={report.village_disparity}
          pbjtComparison={report.pbjt_comparison}
        />
      </div>
    </details>

    <section class="policy-bridge-banner" style="margin-top: 1.25rem" aria-label="Lanjut ke 5 Resep Kebijakan">
      <div>
        <strong>Siap masuk ke keputusan anggaran dan langkah 90 hari lintas OPD?</strong>
        <p style="margin: 0.2rem 0 0; font-size: 0.88rem; color: var(--ink-secondary)">
          Seluruh bukti di atas sudah diringkas menjadi 5 resep kebijakan berbahasa warga lengkap dengan OPD pengampu dan paparan 15 menit.
        </p>
      </div>
      <Link href="/kebijakan" class="btn btn-primary btn-compact" style="flex-shrink: 0">
        <Compass size={14} /><span>Buka 5 Resep Kebijakan</span><ArrowRight size={14} />
      </Link>
    </section>

    <WelfareTrapsAndGaps traps={report.traps} gaps={report.roadmap_gaps} />
  </main>
</AppShell>
{/if}
