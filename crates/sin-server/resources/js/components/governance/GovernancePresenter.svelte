<script lang="ts">
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import type { EpssGovernanceReport } from "@/lib/governance-types";

  export interface GovernanceSlideItem {
    id: string;
    kind: "cover" | "section";
    kicker: string;
    title: string;
    speakerNote: string;
  }

  interface Props {
    report: EpssGovernanceReport;
    current: number;
    audienceOnly?: boolean;
    onChangeIndex: (idx: number) => void;
    onExit: () => void;
  }

  let { report, current, audienceOnly = false, onChangeIndex, onExit }: Props = $props();

  const slides = $derived<GovernanceSlideItem[]>([
    {
      id: "cover",
      kind: "cover",
      kicker: "Bahan Diskusi Bersama · UU No. 28/2026 SDI × EPSS 2026",
      title: `Posisi Resmi IPS ${report.baseline_ips_2026.toFixed(2).replace(".", ",")} (${report.baseline_predicate_2026}) & Penyelarasan Menuju 2028`,
      speakerNote: "Apresiasi capaian IPS 2,90 (34 dari 38 indikator sudah Level 3) sesuai Surat Kepala BPS RI B-365.",
    },
    {
      id: "gaps",
      kind: "section",
      kicker: `4 Prioritas Penutup Gap · ${report.penyelenggara_count} Penyelenggara vs ${report.kegiatan_count} Kegiatan`,
      title: "Empat Indikator di Bawah Level 3 Bukan Beban Operator OPD Semata",
      speakerNote: "Jelaskan bahwa 2 indikator berada di objek Penyelenggara (Forum SDI/Renaksi) dan 2 indikator di Kegiatan Statistik.",
    },
    {
      id: "gates",
      kind: "section",
      kicker: "Aturan Main Resmi · Permendagri 86/2017, PP 12/2019, & Permendagri 14/2026",
      title: "Mengaitkan Satu Pintu Bukti ke 4 Gerbang Resmi Daerah",
      speakerNote: "Satu bukti dukung bersama melayani Renja Bapperida, RKPD IPS, RKA TAPD, dan LPPD Inspektorat sekaligus.",
    },
    {
      id: "processes",
      kind: "section",
      kicker: "Proses Bisnis as Code (BP-01–BP-05) · Hulu ke Hilir",
      title: "Dari Input Hulu ke Titik Keputusan Resmi Daerah",
      speakerNote: "Tunjukkan 5 alur keputusan resmi (Forum SDI, Klinis Bulanan, TPID, KUA-PPAS, Musyawarah Desa).",
    },
    {
      id: "oscal",
      kind: "section",
      kicker: `Katalog NIST OSCAL ${report.oscal_version} · ${report.total_controls} Indikator`,
      title: "Peta Cakupan e-Walidata SIPD vs Peran Walidata & Pembina",
      speakerNote: "Soroti berapa indikator yang belum tertutup e-Walidata sehingga koordinasi Forum SDI sangat menentukan.",
    },
    {
      id: "opds",
      kind: "section",
      kicker: `Kesiapan 23 OPD · Tenggat Transisi ${report.uu28_transition_deadline}`,
      title: "Ritme Pendampingan 2-Lapis Rendah Biaya Menuju EPSS 2028",
      speakerNote: "Arahkan kesepakatan ke klinik daring bulanan ringan dan pleno semesteran menempel jadwal resmi Bapperida.",
    },
  ]);

  const gapControls = $derived(report.controls.filter((c) => c.is_gap_below_l3));
  const opdNeedsAction = $derived(
    report.opd_evaluations.filter((o) => !o.lk01_filled || o.dssd_fill_pct < 50).slice(0, 6)
  );
</script>

<PresentationStageShell
  channelId="tata-kelola"
  deckTitle="Tata Kelola EPSS × UU 28/2026"
  exitLabel="Gulir Halaman"
  audiencePath="/tata-kelola"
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
      <div class="deck-grid-4" style="margin-top:0.75rem">
        <article class="deck-card is-ok">
          <span class="deck-card-lbl">IPS Resmi 2026</span>
          <strong class="deck-card-val">{report.baseline_ips_2026.toFixed(2).replace(".", ",")}</strong>
          <p class="deck-card-sub">{report.baseline_predicate_2026} ({report.official_letter})</p>
        </article>
        <article class="deck-card is-alert">
          <span class="deck-card-lbl">Indikator &lt; Level 3</span>
          <strong class="deck-card-val">{report.gap_count} / {report.total_controls}</strong>
          <p class="deck-card-sub">34 indikator lainnya sudah Level 3</p>
        </article>
        <article class="deck-card">
          <span class="deck-card-lbl">Objek Penilaian</span>
          <strong class="deck-card-val">{report.penyelenggara_count} / {report.kegiatan_count}</strong>
          <p class="deck-card-sub">Penyelenggara vs Kegiatan Statistik</p>
        </article>
        <article class="deck-card is-alert">
          <span class="deck-card-lbl">Tenggat UU 28/2026</span>
          <strong class="deck-card-val">{report.uu28_transition_deadline}</strong>
          <p class="deck-card-sub">Berlaku sejak {report.uu28_effective_date}</p>
        </article>
      </div>

    {:else if slide.id === "gaps"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        {#each gapControls as gap (gap.code)}
          <article class="deck-card is-alert">
            <div style="display:flex; justify-content:space-between; gap:0.4rem">
              <code class="mono">{gap.code}</code>
              <Badge tone="warn">Skor {gap.baseline_score_2026}</Badge>
            </div>
            <strong style="font-size:0.95rem">{gap.title}</strong>
            <p class="deck-card-sub">{gap.guidance}</p>
            <p class="deck-card-sub"><strong>Pengampu:</strong> {gap.lead_role}</p>
          </article>
        {/each}
      </div>

    {:else if slide.id === "gates"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        {#each report.budget_gates as g (g.gate_id)}
          <article class="deck-card is-ok">
            <span class="deck-card-lbl">{g.lead_actor} · {g.mapped_indicator_count} Indikator</span>
            <strong style="font-size:0.95rem">{g.label}</strong>
            <p class="deck-card-sub">{g.summary}</p>
            <p class="deck-card-sub"><strong>Dasar:</strong> {g.legal_basis}</p>
          </article>
        {/each}
      </div>

    {:else if slide.id === "processes"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3">
        {#each report.business_processes as bp (bp.id)}
          <article class="deck-card">
            <span class="deck-card-lbl">{bp.id} · {bp.cycle}</span>
            <strong style="font-size:0.9rem">{bp.title}</strong>
            <p class="deck-card-sub">Titik keputusan: {bp.decision_points.map((d) => d.forum).slice(0, 2).join(" · ")}</p>
          </article>
        {/each}
      </div>

    {:else if slide.id === "oscal"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3" style="margin-bottom:0.7rem">
        <article class="deck-card is-ok"><span class="deck-card-lbl">Tertutup Penuh e-Walidata</span><strong class="deck-card-val">{report.ewalidata_full_count}</strong></article>
        <article class="deck-card"><span class="deck-card-lbl">Parsial di e-Walidata</span><strong class="deck-card-val">{report.ewalidata_partial_count}</strong></article>
        <article class="deck-card is-alert"><span class="deck-card-lbl">Di Luar e-Walidata</span><strong class="deck-card-val">{report.ewalidata_none_count}</strong></article>
      </div>
      <div class="deck-grid-3">
        {#each report.domains as dom (dom.id)}
          <article class="deck-card">
            <span class="deck-card-lbl">{dom.title} ({dom.weight_pct}%)</span>
            <strong class="deck-card-val">{dom.baseline_index_2026.toFixed(2).replace(".", ",")}</strong>
            <p class="deck-card-sub">{dom.indicator_count} indikator · {dom.gap_count} di bawah Level 3</p>
          </article>
        {/each}
      </div>

    {:else}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        <article class="deck-card is-alert">
          <span class="deck-card-lbl">OPD Prioritas Pendampingan Awal ({report.opd_evaluations.length} OPD)</span>
          <ul class="deck-bullets">
            {#each opdNeedsAction as o (o.short_name)}
              <li><strong>{o.short_name}:</strong> DSSD {o.dssd_fill_pct.toFixed(0)}% · LK01 {o.lk01_filled ? "Terisi" : "Belum"}</li>
            {/each}
          </ul>
        </article>
        <article class="deck-card is-ok">
          <span class="deck-card-lbl">Strategi Penyelarasan Rendah Biaya</span>
          <ul class="deck-bullets">
            <li>Pola 2 lapis SK 354/2025: 1 koordinator data OPD + penanggung jawab metadata per bidang.</li>
            <li>Klinik konsistensi bulanan daring + pleno semesteran menempel rapat resmi Bapperida.</li>
            <li>Pemutakhiran daftar data sesuai UU No. 28/2026 sebelum tenggat {report.uu28_transition_deadline}.</li>
          </ul>
        </article>
      </div>
    {/if}
  {/snippet}
</PresentationStageShell>
