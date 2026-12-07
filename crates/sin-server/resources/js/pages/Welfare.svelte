<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import BarChart3 from "lucide-svelte/icons/bar-chart-3";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Database from "lucide-svelte/icons/database";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import WelfareVisualGallery from "@/components/welfare/WelfareVisualGallery.svelte";
  import WelfareMicroPubGallery from "@/components/welfare/WelfareMicroPubGallery.svelte";
  import WelfareLongTrendGallery from "@/components/welfare/WelfareLongTrendGallery.svelte";
  import WelfareMeterGrid from "@/components/welfare/WelfareMeterGrid.svelte";
  import WelfareEnclavePanel from "@/components/welfare/WelfareEnclavePanel.svelte";
  import WelfareTrapsAndGaps from "@/components/welfare/WelfareTrapsAndGaps.svelte";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
  }

  let { report }: Props = $props();
  let activeTab = $state<"all" | "charts" | "meters" | "alert">("all");

  const visibleMeters = $derived(
    activeTab === "alert" ? report.meters.filter((m) => m.status === "alert") : report.meters
  );
</script>

<AppShell title="Dashboard 5+1 Kesejahteraan Warga · Sistem Insight Nasional" activePath="/kesejahteraan" wide={true}>
  <main class="container" style="max-width: 1240px">
    <section class="calm-hero" style="margin-bottom: 1rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">Evaluasi Kesejahteraan Mikro &amp; Anti-Enklave · Lokus {report.ref_area_name}</span>
          <h1 style="margin: 0.25rem 0 0.35rem; font-size: 1.65rem">
            Dashboard 5+1: Mengukur Isi Dompet Warga, Bukan Sekadar Output PDRB
          </h1>
          <p style="margin: 0; max-width: 78ch; color: var(--ink-muted)">
            {report.provenance_note}
          </p>
        </div>
        <div class="calm-meta-bar" style="margin-top: 0">
          <Badge tone="ok"><HeartPulse size={12} /> <span>{report.available_count} Seri Hulu Aktif</span></Badge>
          <Badge tone="neutral"><BarChart3 size={12} /> <span>24 Grafik Visual</span></Badge>
          <Badge tone="warn"><Database size={12} /> <span>{report.gap_count} Celah Peta Jalan</span></Badge>
        </div>
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Pilih Tampilan Dashboard 5+1">
        <button type="button" class="calm-tab" class:is-active={activeTab === "all"} onclick={() => (activeTab = "all")}>
          <span>Tampilan Lengkap</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "charts"} onclick={() => (activeTab = "charts")}>
          <BarChart3 size={14} />
          <span>Fokus 24 Grafik</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "meters"} onclick={() => (activeTab = "meters")}>
          <span>6 Kartu Meteran (5+1)</span>
        </button>
        <button type="button" class="calm-tab" class:is-active={activeTab === "alert"} onclick={() => (activeTab = "alert")}>
          <AlertTriangle size={14} />
          <span>Sinyal Waspada</span>
        </button>
        <Link href="/peta-situs" class="calm-tab">
          <span>Peta Situs Nasional</span>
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

    {#if activeTab === "all" || activeTab === "charts"}
      <WelfareVisualGallery {report} />
      <WelfareMicroPubGallery {report} />
      <WelfareLongTrendGallery {report} />
    {/if}

    {#if activeTab === "all" || activeTab === "meters" || activeTab === "alert"}
      <WelfareMeterGrid meters={visibleMeters} />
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
