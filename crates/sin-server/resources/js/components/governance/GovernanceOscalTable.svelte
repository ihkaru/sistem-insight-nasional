<script lang="ts">
  import Search from "lucide-svelte/icons/search";
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import EmptyState from "@/components/ui/EmptyState.svelte";
  import { safeDec, safeText } from "@/lib/format";
  import type { EpssGovernanceReport } from "@/lib/governance-types";

  interface Props {
    report: EpssGovernanceReport;
    showOpdGates?: boolean;
  }

  let { report, showOpdGates = true }: Props = $props();
  let filterMode = $state<"all" | "gaps" | "penyelenggara" | "kegiatan" | "outside_ewalidata">("all");
  let query = $state("");

  const filteredControls = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return report.controls.filter((c) => {
      if (filterMode === "gaps" && !c.is_gap_below_l3) return false;
      if (filterMode === "penyelenggara" && c.assessment_object !== "penyelenggara") return false;
      if (filterMode === "kegiatan" && c.assessment_object !== "kegiatan_statistik") return false;
      if (filterMode === "outside_ewalidata" && c.ewalidata_coverage !== "belum_tertutup") return false;
      if (!q) return true;
      return (
        c.code.includes(q) ||
        c.title.toLowerCase().includes(q) ||
        c.lead_role.toLowerCase().includes(q) ||
        c.uu28_articles.toLowerCase().includes(q)
      );
    });
  });

  function covLabel(cov: string): string {
    if (cov === "tertutup_penuh") return "Tertutup Penuh";
    if (cov === "parsial") return "Parsial";
    return "Di Luar e-Walidata";
  }
</script>

<div style="margin-top: 1rem">
  <div class="calm-tabs" role="tablist" aria-label="Filter Matriks OSCAL EPSS" style="margin-bottom: 0.75rem">
    <button type="button" class="calm-tab" class:is-active={filterMode === "all"} onclick={() => (filterMode = "all")}>
      Semua ({report.total_controls})
    </button>
    <button type="button" class="calm-tab" class:is-active={filterMode === "gaps"} onclick={() => (filterMode = "gaps")}>
      4 Gap B-365 ({report.gap_count})
    </button>
    <button type="button" class="calm-tab" class:is-active={filterMode === "penyelenggara"} onclick={() => (filterMode = "penyelenggara")}>
      Objek Penyelenggara ({report.penyelenggara_count})
    </button>
    <button type="button" class="calm-tab" class:is-active={filterMode === "kegiatan"} onclick={() => (filterMode = "kegiatan")}>
      Objek Kegiatan ({report.kegiatan_count})
    </button>
    <button type="button" class="calm-tab" class:is-active={filterMode === "outside_ewalidata"} onclick={() => (filterMode = "outside_ewalidata")}>
      Di Luar e-Walidata ({report.ewalidata_none_count})
    </button>
  </div>

  <DataTableFigure
    title={`Matriks Kontrol NIST OSCAL ${report.oscal_version}: 38 Indikator EPSS × UU 28/2026`}
    subtitle={`Menampilkan ${filteredControls.length} dari ${report.total_controls} indikator dengan pemetaan pasal UU 28/2026, cakupan e-Walidata, dan 1 bukti dukung bersama.`}
    scope="Nasional & Mempawah"
    source={`NIST OSCAL Catalog (architecture/governance/epss-uu28-oscal-catalog.json), UU No. 28/2026, & ${report.official_letter}`}
  >
    {#snippet headerAction()}
      <label style="display: flex; align-items: center; gap: 0.4rem; min-width: 240px">
        <span class="sr-only">Cari kode, indikator, pasal, atau peran</span>
        <Search size={15} aria-hidden="true" />
        <input
          type="search"
          placeholder="Cari kode, indikator, pasal, atau peran..."
          bind:value={query}
          style="width: 100%; min-height: 44px; padding: 0.45rem 0.65rem; border-radius: var(--radius-sm); border: 1px solid var(--border-control); background: var(--bg-page); color: var(--ink-primary); font-size: 0.84rem"
        />
      </label>
    {/snippet}

    <thead>
      <tr>
        <th>Kode</th>
        <th>Indikator EPSS</th>
        <th>Objek</th>
        <th style="text-align: right">2026</th>
        <th>Pasal UU 28/2026</th>
        <th>Cakupan e-Walidata</th>
        <th>Peran &amp; 1 Bukti Bersama</th>
      </tr>
    </thead>
    <tbody>
      {#if filteredControls.length === 0}
        <tr>
          <td colspan="7" style="padding: 0.75rem">
            <EmptyState
              compact={true}
              title="Tidak ada indikator EPSS yang cocok"
              description="Coba ubah filter kategori atau kata kunci pencarian."
              actionLabel="Reset Filter"
              onAction={() => { filterMode = "all"; query = ""; }}
            />
          </td>
        </tr>
      {:else}
        {#each filteredControls as c (c.code)}
          <tr>
            <td><code>{c.code}</code></td>
            <td style="overflow-wrap: anywhere">
              <strong>{c.title}</strong>
              <div style="font-size: 0.76rem; color: var(--ink-muted)">
                {c.domain_title} · Bobot {safeDec(c.ips_weight_pct, 2)}%
              </div>
            </td>
            <td>
              <span style="font-size: 0.8rem; font-weight: 600; color: {c.assessment_object === 'penyelenggara' ? 'var(--brand-teal)' : 'var(--ink-secondary)'}">
                {c.assessment_object === "penyelenggara" ? "Penyelenggara" : "Kegiatan"}
              </span>
            </td>
            <td style="text-align: right">
              {#if c.is_gap_below_l3}
                <Badge tone="warn">{c.baseline_score_2026}</Badge>
              {:else}
                <span class="mono" style="font-weight: 700; color: var(--status-ok)">{c.baseline_score_2026}</span>
              {/if}
            </td>
            <td style="font-size: 0.8rem; overflow-wrap: anywhere">{c.uu28_articles}</td>
            <td>
              {#if c.ewalidata_coverage === "belum_tertutup"}
                <Badge tone="warn">{covLabel(c.ewalidata_coverage)}</Badge>
              {:else}
                <span style="font-size: 0.8rem; font-weight: 600; color: {c.ewalidata_coverage === 'tertutup_penuh' ? 'var(--status-ok)' : 'var(--ink-secondary)'}">
                  {covLabel(c.ewalidata_coverage)}
                </span>
              {/if}
            </td>
            <td style="font-size: 0.8rem; max-width: 32ch; overflow-wrap: anywhere">
              <div><strong>{c.lead_role}</strong></div>
              <div style="color: var(--ink-muted)">{c.shared_evidence}</div>
            </td>
          </tr>
        {/each}
      {/if}
    </tbody>
  </DataTableFigure>
</div>

{#if showOpdGates}
  <div style="margin-top: 1rem">
    <DataTableFigure
      title="Evaluasi Policy-as-Code Kesiapan 23 OPD terhadap Gerbang Renja, RKA, & LPPD"
      subtitle="Dihitung deterministik dari profil 23 OPD Bank Oneda, keterisian LK-01 SDS, dan DSSD SIPD e-Walidata sebagai bahan pendampingan kolaboratif."
      scope="Kab. Mempawah · 23 OPD"
      source="Profil Awal 23 OPD Bank Oneda (2026-12-04), SIPD e-Walidata DSSD 6102, & Permendagri 86/2017 / PP 12/2019"
    >
      <thead>
        <tr>
          <th>OPD</th>
          <th>LK-01</th>
          <th style="text-align: right">DSSD</th>
          <th style="text-align: right">Dataset CKAN</th>
          <th>Gerbang Renja</th>
          <th>Gerbang RKA</th>
          <th>Gerbang LPPD</th>
          <th>Usulan Langkah Efisien</th>
        </tr>
      </thead>
      <tbody>
        {#each report.opd_evaluations as opd (opd.short_name)}
          <tr>
            <td>
              <strong>{opd.short_name}</strong>
              <div style="font-size: 0.75rem; color: var(--ink-muted)">{opd.pembinaan_role}</div>
            </td>
            <td>
              {#if opd.lk01_filled}
                <span style="font-size: 0.8rem; font-weight: 600; color: var(--status-ok)">Ya</span>
              {:else}
                <Badge tone="warn">Belum</Badge>
              {/if}
            </td>
            <td style="text-align: right" class="mono">{safeDec(opd.dssd_fill_pct, 1)}%</td>
            <td style="text-align: right" class="mono">{opd.ckan_datasets}</td>
            <td>
              {#if opd.renja_gate_status === "Siap"}
                <span style="font-size: 0.8rem; font-weight: 600; color: var(--status-ok)">Siap</span>
              {:else}
                <Badge tone="warn">{opd.renja_gate_status}</Badge>
              {/if}
            </td>
            <td>
              <span style="font-size: 0.8rem; font-weight: 600; color: {opd.rka_gate_status === 'Selaras' ? 'var(--status-ok)' : 'var(--ink-secondary)'}">
                {opd.rka_gate_status}
              </span>
            </td>
            <td>
              <span style="font-size: 0.8rem; font-weight: 600; color: {opd.lppd_gate_status === 'Terpenuhi' ? 'var(--status-ok)' : 'var(--ink-secondary)'}">
                {opd.lppd_gate_status}
              </span>
            </td>
            <td style="font-size: 0.8rem; overflow-wrap: anywhere">{safeText(opd.priority_actions?.[0])}</td>
          </tr>
        {/each}
      </tbody>
    </DataTableFigure>
  </div>
{/if}
