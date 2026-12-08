<script lang="ts">
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Badge from "@/components/ui/Badge.svelte";
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import MacroTarget2030Panel from "@/components/growth/MacroTarget2030Panel.svelte";
  import WelfareMeterGrid from "@/components/welfare/WelfareMeterGrid.svelte";
  import WelfareExternalPressurePanel from "@/components/welfare/WelfareExternalPressurePanel.svelte";
  import DtsenDesil1Panel from "@/components/welfare/DtsenDesil1Panel.svelte";
  import WelfareEnclavePanel from "@/components/welfare/WelfareEnclavePanel.svelte";
  import WelfareTrapsAndGaps from "@/components/welfare/WelfareTrapsAndGaps.svelte";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  export interface WelfareSlideItem {
    id: string;
    kind: "cover" | "section" | "chart";
    kicker: string;
    title: string;
    speakerNote: string;
  }

  interface Props {
    report: WelfareDashboardReport;
    current: number;
    audienceOnly?: boolean;
    onChangeIndex: (idx: number) => void;
    onExit: () => void;
  }

  let { report, current, audienceOnly = false, onChangeIndex, onExit }: Props = $props();

  const slides = $derived.by((): WelfareSlideItem[] => {
    const items: WelfareSlideItem[] = [
      {
        id: "cover",
        kind: "cover",
        kicker: `Dashboard 5+1 Kesejahteraan Warga · ${report.ref_area_name}`,
        title: "Mengukur Isi Dompet Warga, Bukan Sekadar Output PDRB",
        speakerNote: `Buka rapat dengan menegaskan vonis utama: ${report.headline_verdict.title}. ${report.headline_verdict.decision_rule}`,
      },
      {
        id: "meters",
        kind: "section",
        kicker: "Bagian 01 · Enam Meteran Kesejahteraan",
        title: "Potret 5+1 Meteran Langsung di Dompet Warga Mempawah",
        speakerNote: "Uraikan 6 meteran utama kesejahteraan warga: pengeluaran rumah tangga, ketenagakerjaan, kemiskinan, inflasi pangan, disparitas desa, dan keterkaitan industri.",
      },
    ];
    if (report.macro_targets_2030) {
      items.push({
        id: "target-2030",
        kind: "chart",
        kicker: "Visualisasi 01 · Peta Jalan 2015–2030",
        title: "Lintasan 6 Indikator Makro Mempawah Menuju Target 2030",
        speakerNote: "Tunjukkan posisi capaian aktual BPS terhadap target 2025–2030 agar pimpinan melihat fokus percepatan secara cepat.",
      });
    }
    if (report.dtsen_live) {
      items.push({
        id: "dtsen",
        kind: "chart",
        kicker: `Visualisasi 02 · Peta Sebaran Desil 1 (${report.dtsen_live.villages_covered} Desa)`,
        title: "Peta Kemiskinan Ekstrem Desil 1 & Prioritas Intervensi Wilayah",
        speakerNote: "Klik salah satu desa di peta interaktif untuk memperlihatkan sebaran hingga tingkat SLS sehingga bantuan dan program padat karya tepat sasaran.",
      });
    }
    if (report.external_pressure_live) {
      items.push({
        id: "external",
        kind: "chart",
        kicker: "Visualisasi 03 · Tekanan Eksternal Pangan & Daya Beli",
        title: "Pengaruh Kurs, Harga Pangan, & Cuaca terhadap Dompet Warga",
        speakerNote: "Soroti faktor eksternal yang langsung memengaruhi harga pangan pokok dan biaya hidup warga di pasar lokal.",
      });
    }
    items.push(
      {
        id: "enclave",
        kind: "chart",
        kicker: "Visualisasi 04 · Analisis Enklave & Disparitas Desa",
        title: "Efek Enklave PDRB, Ketimpangan 60 Desa, & Serapan PBJT",
        speakerNote: "Bandingkan pertumbuhan output proyek besar dengan belanja lokal dan disparitas status desa antar kecamatan.",
      },
      {
        id: "traps",
        kind: "section",
        kicker: "Penutup · Kewaspadaan Membaca Angka & Celah Data",
        title: "Jebakan Interpretasi Statistik & Celah Peta Jalan Data OPD",
        speakerNote: "Tutup paparan dengan mengingatkan batas interpretasi statistik serta celah data OPD yang perlu ditutup bersama Walidata dan BPS.",
      }
    );
    return items;
  });
</script>

<PresentationStageShell
  channelId="kesejahteraan-5plus1"
  deckTitle="Dashboard 5+1 Kesejahteraan"
  exitLabel="Mode Halaman"
  audiencePath="/kesejahteraan"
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
      <div style="display:flex; align-items:center; gap:0.5rem; margin-bottom:0.75rem; flex-wrap:wrap">
        <Badge tone="warn"><AlertTriangle size={12} /> <span>{report.headline_verdict.status_label}</span></Badge>
        <Badge tone="ok"><HeartPulse size={12} /> <span>{report.available_count} Data Resmi Aktif</span></Badge>
      </div>
      <p class="deck-lead">{report.headline_verdict.summary}</p>
      <div class="welfare-verdict-rule" style="margin-top: 1rem">
        <strong>{report.headline_verdict.decision_rule}</strong>
      </div>
      <div class="deck-meta-row">
        <span>Wilayah: <strong>{report.ref_area_name}</strong></span>
        <span>Visualisasi: <strong>26 Grafik + Peta 67 Desa</strong></span>
        <span>Slide: <strong>{slides.length} bagian interaktif</strong></span>
      </div>
    {:else if slide.id === "meters"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <WelfareMeterGrid meters={report.meters} />
    {:else if slide.id === "target-2030" && report.macro_targets_2030}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <MacroTarget2030Panel tracker={report.macro_targets_2030} />
    {:else if slide.id === "dtsen" && report.dtsen_live}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <DtsenDesil1Panel dtsen={report.dtsen_live} />
    {:else if slide.id === "external" && report.external_pressure_live}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <WelfareExternalPressurePanel pressure={report.external_pressure_live} />
    {:else if slide.id === "enclave"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <WelfareEnclavePanel
        enclaveSeries={report.enclave_series}
        villageDisparity={report.village_disparity}
        pbjtComparison={report.pbjt_comparison}
      />
    {:else}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <WelfareTrapsAndGaps traps={report.traps} gaps={report.roadmap_gaps} />
    {/if}
  {/snippet}
</PresentationStageShell>
