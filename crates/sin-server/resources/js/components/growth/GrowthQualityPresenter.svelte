<script lang="ts">
  import Activity from "lucide-svelte/icons/activity";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Badge from "@/components/ui/Badge.svelte";
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import GrowthKpiGrid from "@/components/growth/GrowthKpiGrid.svelte";
  import GrowthQualityCharts from "@/components/growth/GrowthQualityCharts.svelte";
  import GrowthRulesAndLeaks from "@/components/growth/GrowthRulesAndLeaks.svelte";
  import ExternalSignalsPanel from "@/components/growth/ExternalSignalsPanel.svelte";
  import MacroTarget2030Panel from "@/components/growth/MacroTarget2030Panel.svelte";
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

  const slides = $derived.by((): GrowthSlideItem[] => {
    const items: GrowthSlideItem[] = [
      {
        id: "cover",
        kind: "cover",
        kicker: report.core_thesis.kicker,
        title: report.core_thesis.title,
        speakerNote: `Mulai paparan dengan menegaskan tesis inti: ${report.core_thesis.key_principle}`,
      },
      {
        id: "id-summary",
        kind: "section",
        kicker: "Bagian 01 · Skala Nasional (Indonesia)",
        title: report.indonesia.verdict_title,
        speakerNote: `Soroti 4 sinyal kunci Indonesia: PDB stabil ~5,1%–5,5%, tetapi informalitas tetap tinggi dan belanja pajak + bunga utang menyempitkan ruang APBN.`,
      },
      {
        id: "id-charts",
        kind: "chart",
        kicker: "Visualisasi 01 · Tren Makro & Fiskal Nasional",
        title: "PDB vs Konsumsi Warga, Tax Ratio, & Titik Bocor APBN",
        speakerNote: "Tunjukkan perbandingan laju PDB dengan konsumsi rumah tangga (PK-RT), tax ratio vs ASEAN, dan lonjakan belanja perpajakan serta bunga utang.",
      },
      {
        id: "mpw-summary",
        kind: "section",
        kicker: "Bagian 02 · Studi Kasus Kab. Mempawah",
        title: report.mempawah.verdict_title,
        speakerNote: "Alihkan fokus ke Kabupaten Mempawah sebagai bukti empiris daerah proyek strategis besar: PDRB melesat, tetapi PAD dan belanja modal masih terbatas.",
      },
      {
        id: "mpw-charts",
        kind: "chart",
        kicker: "Visualisasi 02 · PDRB, Struktur APBD, & Tenaga Kerja Mempawah",
        title: "PDRB 2011–2026, Kemandirian APBD, & Struktur Kerja Formal/Informal",
        speakerNote: "Jelaskan mengapa lonjakan PDRB proyek besar tidak otomatis masuk ke PAD atau langsung memformalkan mayoritas tenaga kerja lokal.",
      },
    ];
    if (report.macro_targets_2030) {
      items.push({
        id: "target-2030",
        kind: "chart",
        kicker: "Visualisasi 03 · Peta Jalan 2015–2030",
        title: "Lintasan 6 Indikator Makro Mempawah Menuju Target 2030",
        speakerNote: "Gunakan 6 grafik lintasan ini untuk memantau indikator mana yang sudah melampaui target 2030 dan mana yang butuh percepatan segera.",
      });
    }
    if (report.external_signals) {
      items.push({
        id: "external",
        kind: "chart",
        kicker: "Visualisasi 04 · Tekanan Eksternal Makro & Iklim",
        title: "Nilai Tukar Rupiah, BI Rate, Komoditas, & Anomali Iklim",
        speakerNote: "Tunjukkan faktor eksternal jangka panjang (kurs, suku bunga, CPO/pangan, ENSO, curah hujan) yang ikut memengaruhi daya beli warga Mempawah.",
      });
    }
    items.push({
      id: "rules-action",
      kind: "section",
      kicker: "Penutup · Aturan Main Fiskal & Langkah Koreksi Mempawah",
      title: "4 Titik Kebocoran Fiskal & Langkah Nyata Agar Pertumbuhan Terasa Warga",
      speakerNote: "Tutup paparan dengan langkah konkret di tingkat kabupaten agar pertumbuhan ekonomi lebih cepat mengalir lewat jalur pasar & tenaga kerja lokal.",
    });
    return items;
  });
</script>

<PresentationStageShell
  channelId="kualitas-pertumbuhan"
  deckTitle="Kualitas Pertumbuhan Ekonomi"
  exitLabel="Mode Halaman"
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
      <div class="welfare-verdict-rule" style="margin-top: 1.1rem">
        <strong>Prinsip baca:</strong> {report.core_thesis.key_principle}
      </div>
      <div class="deck-meta-row">
        <span>Cakupan: <strong>Nasional (RI) → Kab. Mempawah</strong></span>
        <span>Sumber Live: <strong>{report.pg_rows_hydrated ?? 0} seri PostgreSQL</strong></span>
        <span>Slide: <strong>{slides.length} bagian interaktif</strong></span>
      </div>
    {:else if slide.id === "id-summary" || slide.id === "mpw-summary"}
      {@const active = slide.id === "id-summary" ? report.indonesia : report.mempawah}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{active.verdict_title}</h2>
      <div style="display:flex; align-items:center; gap:0.5rem; margin-bottom:0.65rem; flex-wrap:wrap">
        <Badge tone="warn"><ShieldAlert size={12} /> <span>{active.verdict_badge}</span></Badge>
        <Badge tone="neutral"><Activity size={12} /> <span>{active.scope_name}</span></Badge>
      </div>
      <p class="deck-body" style="margin:0 0 1rem">{active.verdict_summary}</p>
      <GrowthKpiGrid kpis={active.kpis} compact={true} />
    {:else if slide.id === "id-charts"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <GrowthQualityCharts scope="indonesia" indonesia={report.indonesia} mempawah={report.mempawah} />
    {:else if slide.id === "mpw-charts"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <GrowthQualityCharts scope="mempawah" indonesia={report.indonesia} mempawah={report.mempawah} />
    {:else if slide.id === "target-2030" && report.macro_targets_2030}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <MacroTarget2030Panel tracker={report.macro_targets_2030} />
    {:else if slide.id === "external" && report.external_signals}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <ExternalSignalsPanel signals={report.external_signals} />
    {:else}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <section class="card" style="padding:1rem 1.15rem; margin-bottom:1rem">
        <strong style="display:block; margin-bottom:0.45rem">Langkah Koreksi Lokal Kabupaten Mempawah</strong>
        <ol style="margin:0; padding-left:1.25rem; display:flex; flex-direction:column; gap:0.4rem; font-size:0.9rem">
          {#each report.mempawah.local_countermeasures as item (item)}
            <li>{item}</li>
          {/each}
        </ol>
      </section>
      <GrowthRulesAndLeaks
        scope="mempawah"
        rules={report.four_structural_rules}
        leaks={report.four_fiscal_leaks}
        channels={report.two_channels}
      />
    {/if}
  {/snippet}
</PresentationStageShell>
