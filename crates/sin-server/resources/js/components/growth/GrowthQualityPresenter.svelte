<script lang="ts">
  import Activity from "lucide-svelte/icons/activity";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Badge from "@/components/ui/Badge.svelte";
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import GrowthKpiGrid from "@/components/growth/GrowthKpiGrid.svelte";
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import { findProvisionalIndices } from "@/lib/line-chart-geometry";
  import type { GrowthQualityReport } from "@/lib/growth-quality-types";

  export interface GrowthSlideItem {
    id: string;
    kind: "cover" | "section" | "chart";
    kicker: string;
    title: string;
    speakerNote: string;
  }

  interface Props {
    report: GrowthQualityReport;
    current: number;
    audienceOnly?: boolean;
    onChangeIndex: (idx: number) => void;
    onExit: () => void;
  }

  let { report, current, audienceOnly = false, onChangeIndex, onExit }: Props = $props();

  const mpGdpLabels = $derived(report.mempawah.growth_vs_consumption.map((p) => p.period));
  const mpApbdLabels = $derived(report.mempawah.apbd_structure_series.map((p) => p.year));
  const idGdpLabels = $derived(report.indonesia.growth_vs_consumption.map((p) => p.period));
  const idFiscLabels = $derived(report.indonesia.fiscal_space_series.map((p) => p.year));

  const slides = $derived.by((): GrowthSlideItem[] => {
    const items: GrowthSlideItem[] = [
      {
        id: "cover",
        kind: "cover",
        kicker: report.core_thesis.kicker,
        title: report.core_thesis.title,
        speakerNote: `Mulai paparan dari tesis inti: ${report.core_thesis.key_principle}`,
      },
      {
        id: "mpw-summary",
        kind: "section",
        kicker: "Bagian 01 · Studi Kasus Kab. Mempawah",
        title: report.mempawah.verdict_title,
        speakerNote: "Soroti realitas Mempawah: PDRB melesat (+8,24% di 2025 & +7,67% sementara Q3 2026), tetapi APBD menyusut, modal 7,91%, dan informalitas 57,39%.",
      },
      {
        id: "mpw-charts",
        kind: "chart",
        kicker: "Visualisasi 01 · PDRB Mempawah vs APBD Daerah",
        title: "PDRB 2011–2026 Q3* vs Ketergantungan TKDD/PAD",
        speakerNote: "Tegaskan titik 2026 Q3 masih sementara (tahunan rilis Feb–Mar 2027) dan pajak korporasi besar masuk ke pusat lewat UU 1/2022 HKPD.",
      },
    ];
    if (report.macro_targets_2030) {
      items.push({
        id: "target-2030",
        kind: "chart",
        kicker: "Visualisasi 02 · Peta Jalan 2015–2030",
        title: "Posisi 6 Indikator Makro Mempawah Terhadap Target 2030",
        speakerNote: "Tunjukkan 2 indikator sudah lampaui 2030, 2 di atas target (termasuk LPE TW III 2026 sementara), dan 2 perlu percepatan.",
      });
    }
    items.push(
      {
        id: "id-summary",
        kind: "section",
        kicker: "Bagian 02 · Konteks Nasional (Indonesia)",
        title: report.indonesia.verdict_title,
        speakerNote: "Tunjukkan pola yang sama di tingkat nasional: PDB stabil 5%+, tetapi pekerja informal 57,93% dan ruang fiskal terjepit belanja kaku.",
      },
      {
        id: "id-charts",
        kind: "chart",
        kicker: "Visualisasi 03 · Tren Makro & Ruang Fiskal Nasional",
        title: "PDB vs Konsumsi Warga (PK-RT) & Tax Ratio vs Defisit",
        speakerNote: "Bandingkan kestabilan PDB terhadap konsumsi warga dan stagnasi tax ratio di ~10% PDB.",
      }
    );
    if (report.external_signals) {
      items.push({
        id: "external",
        kind: "section",
        kicker: "Visualisasi 04 · Sinyal Cepat Eksternal",
        title: "Nilai Tukar Rupiah, BI-Rate, Komoditas Global, & Iklim",
        speakerNote: "Soroti faktor eksternal yang memengaruhi ongkos pangan, harga sawit/karet, dan operasional logistik.",
      });
    }
    items.push({
      id: "rules-action",
      kind: "section",
      kicker: "Penutup · 4 Titik Bocor & Langkah Koreksi Mempawah",
      title: "Bagaimana Pertumbuhan Besar Lebih Cepat Terasa di Warga",
      speakerNote: "Tutup dengan 4 langkah konkret yang berada dalam kendali penuh Pemda Kabupaten Mempawah.",
    });
    return items;
  });
</script>

<PresentationStageShell
  channelId="kualitas-pertumbuhan"
  deckTitle="Paparan Kualitas Pertumbuhan"
  exitLabel="Gulir Halaman"
  audiencePath="/kualitas-pertumbuhan"
  {slides}
  {current}
  {audienceOnly}
  wideStage={true}
  {onChangeIndex}
  onExit={() => onExit()}
>
  {#snippet renderSlide(slide)}
    {#if slide.id === "cover"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h1>{slide.title}</h1>
      <p class="deck-lead">{report.core_thesis.summary}</p>
      <div class="deck-highlight-bar" style="margin-top:0.85rem">
        <strong>Prinsip baca:</strong> {report.core_thesis.key_principle}
      </div>
      <div class="deck-meta-row">
        <span>Cakupan: <strong>Kab. Mempawah → Nasional (RI)</strong></span>
        <span>Sumber Live: <strong>{report.pg_rows_hydrated ?? 0} seri PostgreSQL</strong></span>
        <span>Navigasi: <strong>Kiri / Kanan saja ({slides.length} slide)</strong></span>
      </div>

    {:else if slide.id === "mpw-summary" || slide.id === "id-summary"}
      {@const active = slide.id === "mpw-summary" ? report.mempawah : report.indonesia}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{active.verdict_title}</h2>
      <div style="display:flex; align-items:center; gap:0.45rem; margin-bottom:0.55rem; flex-wrap:wrap">
        <Badge tone="warn"><ShieldAlert size={12} /> <span>{active.verdict_badge}</span></Badge>
        <Badge tone="neutral"><Activity size={12} /> <span>{active.scope_name}</span></Badge>
      </div>
      <p class="deck-body" style="margin:0 0 0.7rem">{active.verdict_summary}</p>
      <GrowthKpiGrid kpis={active.kpis} compact={true} />

    {:else if slide.id === "mpw-charts"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        <WelfareLineChart
          title="PDRB vs Belanja Warga (2011–2026 Q3*)"
          subtitle="Tahunan 2026 belum rilis (terbit Feb–Mar 2027); titik Q3 sementara +7,67% vs PK-RT +4,65%."
          scope="Kab. Mempawah"
          source="BPS Kab. Mempawah (PDRB Pengeluaran 2011–2026 Q3)"
          decimals={2} unit="%"
          labels={mpGdpLabels}
          provisionalIndices={findProvisionalIndices(mpGdpLabels)}
          series={[
            { name: "PDRB (%)", color: "var(--brand-teal)", values: report.mempawah.growth_vs_consumption.map((p) => p.gdp_growth_pct) },
            { name: "PK-RT (%)", color: "var(--accent-clay)", dashed: true, values: report.mempawah.growth_vs_consumption.map((p) => p.pkrt_growth_pct) },
          ]}
        />
        <WelfareLineChart
          title="Struktur APBD: TKDD Pusat vs PAD (2020–2026*)"
          subtitle="PPh Badan & PPN masuk 100% APBN (UU 1/2022 HKPD); 2026* realisasi berjalan DJPK."
          scope="APBD Mempawah"
          source="DJPK Kemenkeu SIKD Kab. Mempawah (2020–2026*)"
          decimals={2} unit="%"
          labels={mpApbdLabels}
          provisionalIndices={findProvisionalIndices(mpApbdLabels)}
          series={[
            { name: "TKDD (%)", color: "var(--accent-clay)", values: report.mempawah.apbd_structure_series.map((p) => p.tkdd_share_pct) },
            { name: "PAD (%)", color: "var(--brand-teal)", dashed: true, values: report.mempawah.apbd_structure_series.map((p) => p.pad_share_pct) },
          ]}
        />
      </div>

    {:else if slide.id === "target-2030" && report.macro_targets_2030}
      {@const tr = report.macro_targets_2030}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3">
        {#each tr.indicators as ind (ind.id)}
          <article class="deck-card" class:is-ok={ind.tone === "ok"} class:is-alert={ind.tone !== "ok"}>
            <div style="display:flex; justify-content:space-between; gap:0.3rem; flex-wrap:wrap">
              <span class="deck-card-lbl">{ind.short_name}</span>
              <Badge tone={ind.tone === "ok" ? "ok" : "warn"}>{ind.status_label}</Badge>
            </div>
            <strong class="deck-card-val">
              {ind.latest_actual.toLocaleString("id-ID", { minimumFractionDigits: ind.decimals, maximumFractionDigits: ind.decimals })}{ind.unit}
            </strong>
            <p class="deck-card-sub">Aktual {ind.latest_period} · Target 2026: {ind.target_2026_label} · 2030: {ind.target_2030_label}</p>
          </article>
        {/each}
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> {tr.source_actual} · {tr.source_target}
      </footer>

    {:else if slide.id === "id-charts"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        <WelfareLineChart
          title="PDB vs Belanja Warga Indonesia (2020–2026 Q3*)"
          subtitle="Titik 2026 Q3 (+5,47% YoY) sementara; tahunan 2026 rilis Feb 2027."
          scope="Indonesia · Nasional"
          source="BPS RI — Pertumbuhan Ekonomi 2020–2026 Q3"
          decimals={2} unit="%"
          labels={idGdpLabels}
          provisionalIndices={findProvisionalIndices(idGdpLabels)}
          series={[
            { name: "PDB (%)", color: "var(--brand-teal)", values: report.indonesia.growth_vs_consumption.map((p) => p.gdp_growth_pct) },
            { name: "PK-RT (%)", color: "var(--accent-clay)", dashed: true, values: report.indonesia.growth_vs_consumption.map((p) => p.pkrt_growth_pct) },
          ]}
        />
        <WelfareLineChart
          title="Ruang Fiskal Nasional: Tax Ratio vs Defisit (% PDB)"
          subtitle="UU 17/2003 mengunci defisit <3% PDB, sementara tax ratio bertahan ~10% PDB."
          scope="Indonesia · APBN"
          source="Kemenkeu RI — LKPP & Nota Keuangan APBN 2020–2025"
          decimals={2} unit="%"
          referenceLines={[{ value: 3, label: "Batas UU 3%", color: "var(--accent-clay)" }]}
          labels={idFiscLabels}
          series={[
            { name: "Tax Ratio (%)", color: "var(--brand-teal)", values: report.indonesia.fiscal_space_series.map((p) => p.tax_ratio_pct) },
            { name: "Defisit (%)", color: "var(--accent-clay)", dashed: true, values: report.indonesia.fiscal_space_series.map((p) => p.deficit_pct_gdp) },
          ]}
        />
      </div>

    {:else if slide.id === "external" && report.external_signals}
      {@const ext = report.external_signals}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3">
        {#each [...ext.fx_monetary_cards.slice(0, 2), ...ext.commodity_cards.slice(0, 2), ...ext.climate_cards.slice(0, 2)] as c (c.id)}
          <article class="deck-card">
            <span class="deck-card-lbl">{c.label} · {c.period}</span>
            <strong class="deck-card-val">{c.value}</strong>
            <p class="deck-card-sub">{c.relevance}</p>
          </article>
        {/each}
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> PostgreSQL Live (ECB/Frankfurter, BIS SDMX, World Bank Pink Sheet, NOAA, Open-Meteo, BMKG)
      </footer>

    {:else}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        <article class="deck-card is-alert">
          <span class="deck-card-lbl">4 Titik Kebocoran Fiskal</span>
          <ul class="deck-bullets">
            {#each report.four_fiscal_leaks as leak (leak.stage)}
              <li><strong>{leak.stage}:</strong> {leak.mempawah_evidence}</li>
            {/each}
          </ul>
        </article>
        <article class="deck-card is-ok">
          <span class="deck-card-lbl">Langkah Koreksi Lokal Mempawah</span>
          <ol class="deck-bullets">
            {#each report.mempawah.local_countermeasures.slice(0, 5) as step (step)}
              <li>{step}</li>
            {/each}
          </ol>
        </article>
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> UU No. 1/2022 HKPD, DJPK SIKD Kemenkeu, &amp; BPS Kab. Mempawah
      </footer>
    {/if}
  {/snippet}
</PresentationStageShell>
