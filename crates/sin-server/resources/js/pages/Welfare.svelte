<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Database from "lucide-svelte/icons/database";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import WelfareMeterGrid from "@/components/welfare/WelfareMeterGrid.svelte";
  import WelfareEnclavePanel from "@/components/welfare/WelfareEnclavePanel.svelte";
  import WelfareTrapsAndGaps from "@/components/welfare/WelfareTrapsAndGaps.svelte";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  interface Props {
    report: WelfareDashboardReport;
  }

  let { report }: Props = $props();
  let filterMode = $state<"all" | "alert">("all");

  const visibleMeters = $derived(
    filterMode === "alert" ? report.meters.filter((m) => m.status === "alert") : report.meters
  );
</script>

<AppShell title="Dashboard 5+1 Kesejahteraan Warga · Kab. Mempawah" activePath="/kesejahteraan" wide={true}>
  <main class="container" style="max-width: 1240px">
    <section class="calm-hero" style="margin-bottom: 1rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">Evaluasi Kesejahteraan Mikro &amp; Anti-Enklave · {report.ref_area_name}</span>
          <h1 style="margin: 0.25rem 0 0.35rem; font-size: 1.65rem">
            Dashboard 5+1: Mengukur Isi Dompet Warga, Bukan Sekadar Output PDRB
          </h1>
          <p style="margin: 0; max-width: 78ch; color: var(--ink-muted)">
            {report.provenance_note}
          </p>
        </div>
        <div class="calm-meta-bar" style="margin-top: 0">
          <Badge tone="ok"><HeartPulse size={12} /> <span>{report.available_count} Seri Hulu Tersedia</span></Badge>
          <Badge tone="warn"><Database size={12} /> <span>{report.gap_count} Celah Peta Jalan</span></Badge>
          <Badge tone="neutral">Pembaruan {report.generated_date}</Badge>
        </div>
      </div>

      <div class="calm-tabs" role="tablist" aria-label="Filter Tampilan Meteran">
        <button
          type="button"
          class="calm-tab"
          class:is-active={filterMode === "all"}
          onclick={() => (filterMode = "all")}
        >
          <span>Semua Meteran (5+1)</span>
        </button>
        <button
          type="button"
          class="calm-tab"
          class:is-active={filterMode === "alert"}
          onclick={() => (filterMode = "alert")}
        >
          <AlertTriangle size={14} />
          <span>Fokus Sinyal Waspada</span>
        </button>
        <Link href="/peta-jalan" class="calm-tab">
          <span>Lihat Peta Jalan Penutupan Celah</span>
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

    <WelfareMeterGrid meters={visibleMeters} />

    <WelfareEnclavePanel
      enclaveSeries={report.enclave_series}
      villageDisparity={report.village_disparity}
      pbjtComparison={report.pbjt_comparison}
    />

    <WelfareTrapsAndGaps traps={report.traps} gaps={report.roadmap_gaps} />
  </main>
</AppShell>
