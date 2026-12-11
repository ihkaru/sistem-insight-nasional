<script lang="ts">
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import GovernanceKpiAndGates from "@/components/governance/GovernanceKpiAndGates.svelte";
  import GovernanceOscalTable from "@/components/governance/GovernanceOscalTable.svelte";
  import GovernanceProcessWorkflows from "@/components/governance/GovernanceProcessWorkflows.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import type { EpssGovernanceReport } from "@/lib/governance-types";

  interface Props {
    report: EpssGovernanceReport;
    current: number;
    audienceOnly?: boolean;
    onChangeIndex: (idx: number) => void;
    onExit: () => void;
  }

  let { report, current, audienceOnly = false, onChangeIndex, onExit }: Props = $props();

  const slides = $derived([
    {
      id: "cover",
      kicker: "Bahan Diskusi Bersama · UU No. 28/2026 SDI × EPSS 2026",
      title: `Posisi Resmi IPS ${report.baseline_ips_2026.toFixed(2).replace(".", ",")} (Baik) & Peluang Penyelarasan Bersama`,
      speakerNote: "Mulai dengan mengapresiasi capaian IPS 2,90 (34 dari 38 indikator sudah Level 3) sesuai Surat Kepala BPS RI B-365.",
    },
    {
      id: "gaps",
      kicker: "4 Prioritas Penutup Gap · 16 Penyelenggara vs 22 Kegiatan",
      title: "Empat Indikator di Bawah Level 3 Bukan Beban Operator OPD Semata",
      speakerNote: "Jelaskan bahwa 40302 & 50301 adalah objek Penyelenggara (Forum SDI/Renaksi), sedangkan 20502 & 30302 adalah SOP & analisis lokus.",
    },
    {
      id: "gates",
      kicker: "Aturan Main Resmi · Permendagri 86/2017, PP 12/2019, & Permendagri 14/2026",
      title: "Mengaitkan Satu Pintu Bukti ke 4 Gerbang Resmi Daerah",
      speakerNote: "Tunjukkan bagaimana 1 bukti dukung bersama melayani Renja Bapperida, RKPD IPS, RKA TAPD, dan LPPD Inspektorat sekaligus.",
    },
    {
      id: "processes",
      kicker: "Proses Bisnis as Code (BP-01–BP-05) · Hulu ke Hilir",
      title: "Dari Input Hulu ke Titik Keputusan & Celah Konteks Lapangan",
      speakerNote: "Jelaskan bahwa insight terikat ke jendela keputusan resmi (Forum SDI, Klinis Bulanan, TPID, KUA-PPAS, Musyawarah Desa) sekaligus mencatat celah konteks secara jujur.",
    },
    {
      id: "oscal",
      kicker: `Katalog NIST OSCAL ${report.oscal_version} · 38 Indikator`,
      title: "Peta Cakupan e-Walidata SIPD & Pasal Kunci UU No. 28/2026",
      speakerNote: "Gunakan filter untuk melihat indikator mana yang di luar cakupan e-Walidata sehingga peran Walidata Diskominfo & Pembina BPS sangat vital.",
    },
    {
      id: "opds",
      kicker: "Evaluasi Pendampingan 23 OPD · Ritme 2-Lapis Low-Cost",
      title: "Peta Kesiapan Awal 23 OPD Menuju Tenggat 3 November 2027",
      speakerNote: "Arahkan diskusi pada pendampingan klinik bulanan daring (Rp0) & pleno semesteran menempel jadwal resmi Bapperida.",
    },
  ]);

  const activeSlide = $derived(slides[current] ?? slides[0]);
  const gapControls = $derived(report.controls.filter((c) => c.is_gap_below_l3));
</script>

<PresentationStageShell
  channelId="tata-kelola"
  deckTitle="Tata Kelola EPSS × UU 28/2026"
  totalSlides={slides.length}
  {current}
  {audienceOnly}
  speakerNote={activeSlide.speakerNote}
  {onChangeIndex}
  {onExit}
>
  <div class="article-pres-slide">
    <span class="kicker">{activeSlide.kicker}</span>
    <h1 class="article-pres-title">{activeSlide.title}</h1>

    {#if activeSlide.id === "cover"}
      <GovernanceKpiAndGates {report} compact={true} />
    {:else if activeSlide.id === "gaps"}
      <div class="growth-kpi-grid" style="margin-top: 1rem">
        {#each gapControls as gap (gap.code)}
          <article class="growth-kpi-card">
            <div style="display: flex; justify-content: space-between; gap: 0.4rem">
              <code>{gap.code}</code>
              <Badge tone="warn">Skor {gap.baseline_score_2026}</Badge>
            </div>
            <h3 style="margin: 0.35rem 0 0.25rem; font-size: 0.98rem">{gap.title}</h3>
            <p style="margin: 0 0 0.4rem; font-size: 0.82rem; color: var(--ink-secondary)">{gap.guidance}</p>
            <div style="font-size: 0.78rem; color: var(--ink-muted)">
              <strong>Pengampu:</strong> {gap.lead_role}
            </div>
          </article>
        {/each}
      </div>
    {:else if activeSlide.id === "gates"}
      <GovernanceKpiAndGates {report} compact={false} />
    {:else if activeSlide.id === "processes"}
      <GovernanceProcessWorkflows {report} compact={true} />
    {:else if activeSlide.id === "oscal"}
      <GovernanceOscalTable {report} showOpdGates={false} />
    {:else}
      <GovernanceOscalTable {report} showOpdGates={true} />
    {/if}
  </div>
</PresentationStageShell>
