<script lang="ts">
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import type { EpssGovernanceReport } from "@/lib/governance-types";

  interface Props {
    report: EpssGovernanceReport;
    compact?: boolean;
  }

  let { report, compact = false }: Props = $props();
</script>

<section class="gov-kpi-grid" aria-label="Ringkasan Tata Kelola EPSS dan UU 28/2026">
  <article class="gov-kpi-card">
    <span class="kicker">Baseline Resmi {report.official_letter}</span>
    <div class="gov-kpi-value">{report.baseline_ips_2026.toFixed(2).replace(".", ",")}</div>
    <p class="gov-kpi-note">
      Predikat <strong>{report.baseline_predicate_2026}</strong> ({report.total_controls - report.gap_count}
      indikator L3 + {report.gap_count} indikator gap).
    </p>
  </article>

  <article class="gov-kpi-card">
    <span class="kicker">Pemisahan Objek Penilaian</span>
    <div class="gov-kpi-value">{report.penyelenggara_count} vs {report.kegiatan_count}</div>
    <p class="gov-kpi-note">
      {report.penyelenggara_count} indikator <strong>Penyelenggara</strong> (lintas-instansi) &amp;
      {report.kegiatan_count} <strong>Kegiatan Statistik</strong>.
    </p>
  </article>

  <article class="gov-kpi-card">
    <span class="kicker">Cakupan SIPD e-Walidata</span>
    <div class="gov-kpi-value">
      {report.ewalidata_full_count} + {report.ewalidata_partial_count}
    </div>
    <p class="gov-kpi-note">
      {report.ewalidata_full_count} penuh, {report.ewalidata_partial_count} parsial, &amp;
      {report.ewalidata_none_count} di luar e-Walidata (butuh Walidata/Forum SDI).
    </p>
  </article>

  <article class="gov-kpi-card">
    <span class="kicker">Tenggat UU No. 28/2026 SDI</span>
    <div class="gov-kpi-value">3 Nov 2027</div>
    <p class="gov-kpi-note">
      Berlaku sejak {report.uu28_effective_date}; batas 1 tahun penyesuaian data daerah &amp; klasifikasi
      (Ps. 137–138).
    </p>
  </article>
</section>

{#if !compact}
  <div style="margin-top: 1rem">
      <DataTableFigure
      title={`Rekapitulasi 5 Domain EPSS (${report.official_letter})`}
      subtitle="Sebaran bobot domain, indeks capaian 2026, serta pemisahan objek Penyelenggara vs Kegiatan Statistik."
      scope="Kab. Mempawah · 6104"
      source={`Surat Kepala BPS RI ${report.official_letter} (10 Nov 2026) & Perban BPS 3/2022`}
    >
      <thead>
        <tr>
          <th>Domain</th>
          <th style="text-align: right">Bobot</th>
          <th style="text-align: right">Indeks 2026</th>
          <th style="text-align: right">Penyelenggara</th>
          <th style="text-align: right">Kegiatan</th>
          <th style="text-align: right">Gap (&lt;L3)</th>
        </tr>
      </thead>
      <tbody>
        {#each report.domains as dom (dom.id)}
          <tr>
            <td><strong>{dom.title}</strong></td>
            <td style="text-align: right">{dom.weight_pct}%</td>
            <td style="text-align: right">
              <strong>{dom.baseline_index_2026.toFixed(2).replace(".", ",")}</strong>
            </td>
            <td style="text-align: right">{dom.penyelenggara_count}</td>
            <td style="text-align: right">{dom.kegiatan_count}</td>
            <td style="text-align: right">
              {#if dom.gap_count > 0}
                <Badge tone="warn">{dom.gap_count} gap</Badge>
              {:else}
                <Badge tone="ok">0 gap</Badge>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </DataTableFigure>
  </div>
{/if}

<section style="margin-top: 1rem" aria-label="4 Gerbang Perencanaan dan Penganggaran Daerah">
  <h2 style="margin: 0 0 0.6rem; font-size: 1.05rem">
    4 Gerbang Resmi Perencanaan, Penganggaran, &amp; Akuntabilitas Daerah
  </h2>
  <div class="gov-kpi-grid">
    {#each report.budget_gates as gate (gate.gate_id)}
      <article class="gov-kpi-card">
        <div style="display: flex; justify-content: space-between; gap: 0.4rem; align-items: flex-start; flex-wrap: wrap">
          <span class="kicker">{gate.legal_basis}</span>
          <span class="mono" style="font-size: 0.74rem; color: var(--brand-teal); font-weight: 700">{gate.mapped_indicator_count} indikator</span>
        </div>
        <h3 style="margin: 0.25rem 0 0.3rem; font-size: 0.96rem">{gate.label}</h3>
        <p style="margin: 0 0 0.45rem; font-size: 0.82rem; color: var(--ink-secondary); line-height: 1.45">
          {gate.summary}
        </p>
        <div style="font-size: 0.78rem; color: var(--ink-muted)">
          <strong>Peran pengampu:</strong> {gate.lead_actor}
        </div>
        {#if gate.gap_indicator_codes.length > 0}
          <div style="margin-top: 0.35rem; font-size: 0.78rem">
            <Badge tone="warn">Gap terkait: {gate.gap_indicator_codes.join(", ")}</Badge>
          </div>
        {/if}
      </article>
    {/each}
  </div>
</section>
