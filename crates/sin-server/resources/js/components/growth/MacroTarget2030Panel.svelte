<script lang="ts">
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import BarChart3 from "lucide-svelte/icons/bar-chart-3";
  import CheckCircle2 from "lucide-svelte/icons/check-circle-2";
  import Table2 from "lucide-svelte/icons/table-2";
  import Target from "lucide-svelte/icons/target";
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import { findProvisionalIndices } from "@/lib/line-chart-geometry";
  import type {
    MacroTargetIndicator,
    MacroTargetTrackerReport,
  } from "@/lib/growth-live-types";

  interface Props {
    tracker: MacroTargetTrackerReport;
  }

  let { tracker }: Props = $props();
  let viewMode = $state<"charts" | "table">("charts");
  let statusFilter = $state<"semua" | "perlu_percepatan" | "melampaui">("semua");

  const targetYears = ["2026", "2027", "2028", "2029", "2030"];

  const visibleIndicators = $derived.by(() => {
    if (statusFilter === "perlu_percepatan") {
      return tracker.indicators.filter((i) => i.status === "perlu_percepatan");
    }
    if (statusFilter === "melampaui") {
      return tracker.indicators.filter((i) => i.status !== "perlu_percepatan");
    }
    return tracker.indicators;
  });

  function fmtVal(v: number, ind: MacroTargetIndicator): string {
    const s = v.toLocaleString("id-ID", {
      minimumFractionDigits: ind.decimals,
      maximumFractionDigits: ind.decimals,
    });
    return `${s}${ind.unit}`;
  }

  function targetCell(ind: MacroTargetIndicator, yr: string): string {
    const pt = ind.points.find((p) => p.year === yr || p.year === `${yr}*`);
    if (!pt || pt.target === null) return "-";
    if (pt.target_low != null && pt.target_high != null) {
      return `${pt.target_low.toFixed(ind.decimals).replace(".", ",")}–${pt.target_high.toFixed(ind.decimals).replace(".", ",")}${ind.unit}`;
    }
    return fmtVal(pt.target, ind);
  }

  function rangeBandFor(ind: MacroTargetIndicator) {
    const hasBand = ind.points.some((p) => p.target_low != null && p.target_high != null);
    if (!hasBand) return undefined;
    return {
      low: ind.points.map((p) => p.target_low ?? null),
      high: ind.points.map((p) => p.target_high ?? null),
      color: "var(--accent-clay)",
      label: "Rentang Target 2025–2030",
    };
  }
</script>

<section class="mt2030-section" aria-label="Pemantau Target Indikator Makro Kabupaten Mempawah 2015–2030">
  <div class="mt2030-head">
    <div>
      <span class="kicker">Pemantau Target Makro RPJMD &amp; RKPD · {tracker.ref_area_name}</span>
      <h2 style="margin: 0.2rem 0 0.25rem; font-size: 1.2rem">
        Posisi Realisasi BPS (2015–2026) vs Target Resmi 2026–2030
      </h2>
      <p style="margin: 0; font-size: 0.85rem; color: var(--ink-muted)">
        Seluruh 6 indikator makro utama LPPD/RKPD dibandingkan langsung antara realisasi BPS di PostgreSQL dan lintasan target 2030. Titik bertanda bintang (<strong>*</strong>) dan garis putus menandakan angka sementara (PDRB tahunan 2026 belum rilis).
      </p>
    </div>
    <div class="mt2030-badges">
      <Badge tone="ok"><CheckCircle2 size={12} /> <span>{tracker.count_melampaui_2030} Sudah Lampaui 2030</span></Badge>
      <Badge tone="ok"><Target size={12} /> <span>{tracker.count_di_atas_target} Di Atas Target 2026</span></Badge>
      <Badge tone="warn"><AlertTriangle size={12} /> <span>{tracker.count_perlu_percepatan} Perlu Percepatan</span></Badge>
    </div>
  </div>

  <div class="mt2030-controls">
    <div class="mt2030-group" role="group" aria-label="Saring status target makro">
      <button type="button" class="calm-tab" class:is-active={statusFilter === "semua"} onclick={() => (statusFilter = "semua")}>
        <span>Semua 6 Indikator</span>
      </button>
      <button type="button" class="calm-tab" class:is-active={statusFilter === "perlu_percepatan"} onclick={() => (statusFilter = "perlu_percepatan")}>
        <AlertTriangle size={13} />
        <span>Fokus Perlu Percepatan ({tracker.count_perlu_percepatan})</span>
      </button>
      <button type="button" class="calm-tab" class:is-active={statusFilter === "melampaui"} onclick={() => (statusFilter = "melampaui")}>
        <CheckCircle2 size={13} />
        <span>Sesuai / Melampaui ({tracker.count_melampaui_2030 + tracker.count_di_atas_target})</span>
      </button>
    </div>

    <div class="mt2030-group" role="group" aria-label="Mode tampilan target makro">
      <button type="button" class="calm-tab" class:is-active={viewMode === "charts"} onclick={() => (viewMode = "charts")}>
        <BarChart3 size={13} />
        <span>Grafik Lintasan 2015–2030</span>
      </button>
      <button type="button" class="calm-tab" class:is-active={viewMode === "table"} onclick={() => (viewMode = "table")}>
        <Table2 size={13} />
        <span>Tabel Target 2026–2030</span>
      </button>
    </div>
  </div>

  {#if visibleIndicators.length === 0}
    <EmptyState
      title="Tidak ada indikator makro yang cocok dengan saringan ini"
      description="Seluruh indikator saat ini berada pada kategori lain."
      actionLabel="Tampilkan Semua 6 Indikator"
      onAction={() => (statusFilter = "semua")}
    />
  {:else if viewMode === "charts"}
    <div class="welfare-gallery-grid">
      {#each visibleIndicators as ind (ind.id)}
        <div class="mt2030-card-wrap">
          <div class="mt2030-strip">
            <Badge tone={ind.tone === "ok" ? "ok" : "warn"}>{ind.status_label}</Badge>
            <span class="mt2030-kv">
              Aktual {ind.latest_period}: <strong>{fmtVal(ind.latest_actual, ind)}</strong>
            </span>
            <span class="mt2030-kv">
              Target 2026: <strong>{ind.target_2026_label}</strong> · 2030: <strong>{ind.target_2030_label}</strong>
            </span>
          </div>
          <WelfareLineChart
            title={`${ind.name} (${ind.points[0]?.year ?? "2015"}–2030)`}
            subtitle={`${ind.gap_summary}. ${ind.policy_note}`}
            scope={ind.direction === "lower" ? "Makin rendah makin baik" : "Makin tinggi makin baik"}
            source={`${ind.source_actual} · Target: ${ind.source_target}`}
            decimals={ind.decimals}
            unit={ind.unit}
            labels={ind.points.map((p) => p.year)}
            band={rangeBandFor(ind)}
            provisionalIndices={findProvisionalIndices(ind.points.map((p) => p.year))}
            provisionalNote={ind.provisional_note}
            series={[
              {
                name: "Realisasi BPS",
                color: "var(--brand-teal)",
                values: ind.points.map((p) => p.actual),
              },
              {
                name: "Target Resmi 2025–2030",
                color: "var(--accent-clay)",
                dashed: true,
                provisional: false,
                values: ind.points.map((p) => p.target),
              },
            ]}
          />
        </div>
      {/each}
    </div>
  {:else}
    <DataTableFigure
      title="Ringkasan Target Indikator Makro Kab. Mempawah 2026–2030 vs Capaian Terkini BPS"
      subtitle="Membandingkan langsung posisi realisasi BPS terakhir terhadap seluruh kolom target tahunan 2026–2030."
      scope="6 Indikator Makro LPPD / RKPD"
      source={`${tracker.source_actual} · ${tracker.source_target}`}
      caption="Tabel perbandingan capaian terkini BPS dengan target tahunan 2026–2030 Kabupaten Mempawah"
    >
      <thead>
        <tr>
          <th>Indikator Makro</th>
          <th>Aktual Terkini</th>
          {#each targetYears as yr (yr)}
            <th>{yr}</th>
          {/each}
          <th>Status</th>
        </tr>
      </thead>
      <tbody>
        {#each visibleIndicators as ind (ind.id)}
          <tr>
            <td>
              <strong>{ind.short_name}</strong>
              <div style="font-size: 0.74rem; color: var(--ink-muted)">{ind.gap_summary}</div>
            </td>
            <td style="font-family: var(--font-mono); white-space: nowrap">
              <strong>{fmtVal(ind.latest_actual, ind)}</strong>
              <div style="font-size: 0.72rem; color: var(--ink-muted)">{ind.latest_period}</div>
            </td>
            {#each targetYears as yr (yr)}
              <td style="font-family: var(--font-mono); white-space: nowrap">{targetCell(ind, yr)}</td>
            {/each}
            <td><Badge tone={ind.tone === "ok" ? "ok" : "warn"}>{ind.status_label}</Badge></td>
          </tr>
        {/each}
      </tbody>
    </DataTableFigure>
  {/if}
</section>

<style>
  .mt2030-section { margin: 1.5rem 0 1.4rem; }
  .mt2030-head {
    display: flex; justify-content: space-between; align-items: flex-start;
    gap: 0.75rem; flex-wrap: wrap; margin-bottom: 0.75rem;
  }
  .mt2030-badges { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .mt2030-controls {
    display: flex; justify-content: space-between; align-items: center;
    gap: 0.6rem; flex-wrap: wrap; margin-bottom: 0.9rem;
  }
  .mt2030-group { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .mt2030-card-wrap { display: flex; flex-direction: column; gap: 0.35rem; min-width: 0; }
  .mt2030-strip {
    display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;
    padding: 0.45rem 0.68rem; border-radius: var(--radius-sm, 6px);
    background: var(--bg-subtle);
    border: 1px solid var(--border-rule); font-size: 0.78rem;
  }
  .mt2030-kv { color: var(--ink-secondary); font-family: var(--font-mono); font-size: 0.75rem; }
</style>
