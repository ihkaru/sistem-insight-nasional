<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import Activity from "lucide-svelte/icons/activity";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import ListChecks from "lucide-svelte/icons/list-checks";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Badge from "@/components/ui/Badge.svelte";
  import KpiStrip from "@/components/ui/KpiStrip.svelte";
  import ChartFigure from "@/components/ui/ChartFigure.svelte";
  import ArticleCard from "@/components/ui/ArticleCard.svelte";
  import type { EditorialCard, HomeRoleChart, LiveMacroStrip, RoleOption } from "@/lib/types";

  interface Props {
    macro: LiveMacroStrip;
    roles: RoleOption[];
    charts: HomeRoleChart[];
    cards: EditorialCard[];
    totalEvents: number;
    roadmapDone: number;
    roadmapTotal: number;
    roadmapP0: number;
    onSelectRole: (roleId: string) => void;
  }

  let {
    macro,
    roles,
    charts,
    cards,
    totalEvents,
    roadmapDone,
    roadmapTotal,
    roadmapP0,
    onSelectRole,
  }: Props = $props();

  const kpis = $derived([
    { label: `Ekonomi ${macro.pdrb_quarter_label ?? "TW III 2026*"}`, value: macro.pdrb_q1_yoy, note: `Sementara (tahunan 2026 blm rilis) · #2 Kalbar · ${macro.pdrb_q1_adhb}` },
    { label: "Pengangguran (2026)", value: macro.tpt_2026, note: "Target RPJMD 2026: 6,42% · rilis parsial" },
    { label: `Kemiskinan (${macro.kemiskinan_year ?? "2026"})`, value: macro.kemiskinan_2025, note: "Target RPJMD 2026: 4,77%" },
    { label: "IPM Mempawah (2026)", value: macro.ipm_2026, note: `Harapan hidup 75,13 th · ${macro.doctor_badge}` },
  ]);

  const overviewCharts = $derived(charts.filter((c) => c.show_in_overview));
  const prioritySlugs = new Set([
    "simulasi-t1-pdrb-q1-2026",
    "ringkasan-eksekutif-pimpinan",
    "lembar-bahan-tpid",
    "rencana-aksi-sdi-2027-2029",
  ]);
  const govSlugs = new Set([
    "playbook-hub-and-spoke",
    "sop-quality-gate-walidata",
    "arc-opd-2027",
    "klausul-aktualitas-kak-opd",
    "pakta-netralitas-metodologi",
  ]);

  const priorityCards = $derived(cards.filter((c) => !c.is_internal_team && prioritySlugs.has(c.slug)));
  const opdDesaCards = $derived(
    cards.filter((c) => !c.is_internal_team && (c.wave === 3 || c.slug === "4-desa-cantik-mempawah"))
  );
  const govCards = $derived(cards.filter((c) => !c.is_internal_team && govSlugs.has(c.slug)));
  const expertCards = $derived(cards.filter((c) => c.is_internal_team));
</script>

<section aria-label="Gambaran Besar Keseluruhan Portal" in:fly={{ y: 10, duration: 220 }}>
  <section class="hero">
    <div class="hero-kicker">Gambaran Besar · Kabupaten Mempawah · {macro.doctor_badge}</div>
    <h1>Bahan Insight Kebijakan &amp; Tata Kelola Data Mempawah — Nyaman Dibaca di Ponsel, Siap Dipaparkan.</h1>
    <p class="hero-lead">
      Disarikan dari <strong>{macro.total_observations} catatan data resmi terverifikasi</strong> untuk mendukung rapat Pimpinan Daerah, pembinaan 23 OPD, Walidata Diskominfo, TPID, dan 4 Desa Cantik menjelang batas tahun anggaran <strong>31 Desember 2026</strong>.
    </p>
    <div class="masthead-actions">
      <Link href="/kualitas-pertumbuhan" class="btn btn-primary">
        <Activity size={15} />
        <span>Kualitas Pertumbuhan</span>
      </Link>
      <Link href="/kesejahteraan" class="btn btn-teal">
        <HeartPulse size={15} />
        <span>Dashboard 5+1 Kesejahteraan</span>
      </Link>
      <Link href="/timeline" class="btn btn-quiet">
        <GanttChartSquare size={15} />
        <span>Timeline &amp; {totalEvents} Jadwal Resmi</span>
      </Link>
      <Link href="/peta-jalan" class="btn btn-quiet">
        <ListChecks size={15} />
        <span>Peta Jalan ({roadmapDone}/{roadmapTotal} · {roadmapP0} Kritis)</span>
      </Link>
    </div>
    <KpiStrip items={kpis} />
  </section>

  <section class="spotlight" aria-label="Paparan Terpadu Artikel & Slide">
    <div>
      <Badge tone="warn">Artikel &amp; Paparan Satu Sumber · Tanpa Duplikasi</Badge>
      <h2>Ringkasan Eksekutif Pimpinan — Bisa Dibaca Utuh &amp; Langsung Dipaparkan</h2>
      <p>Gunakan komponen artikel dan grafik resmi yang sama persis untuk rapat pimpinan — cukup alihkan tombol <strong>Mode Artikel ↔ Mode Paparan</strong> lengkap dengan transisi halus, catatan pembicara, dan layar audiens.</p>
    </div>
    <div style="display:flex; gap:0.5rem; flex-wrap:wrap; flex-shrink:0">
      <Link href="/insight/ringkasan-eksekutif-pimpinan?mode=paparan" class="btn btn-primary">Mulai Mode Paparan</Link>
      <Link href="/insight/ringkasan-eksekutif-pimpinan" class="btn btn-quiet">Baca Artikel</Link>
    </div>
  </section>

  {#if overviewCharts.length > 0}
    <section class="wave-section">
      <div class="wave-header">
        <h2>Potret Visual Data Resmi Mempawah</h2>
        <span class="wave-sub">Grafik langsung dari data resmi terverifikasi</span>
      </div>
      <div class="chart-grid">
        {#each overviewCharts as rc (rc.chart.id)}
          <ChartFigure chart={rc.chart} />
        {/each}
      </div>
    </section>
  {/if}

  <div class="filter-bar" role="group" aria-label="Fokus Cepat Peran">
    <span class="control-label" style="margin-right: 0.35rem;">Fokus ke satu peran:</span>
    {#each roles as r (r.id)}
      <button type="button" class="filter-chip" onclick={() => onSelectRole(r.id)}>
        {r.short_label} ({r.article_count})
      </button>
    {/each}
  </div>

  <section class="wave-section">
    <div class="wave-header">
      <h2>Prioritas Rapat Pimpinan &amp; Forum Rutin</h2>
      <span class="wave-sub">Bahan siap pakai untuk rapat pimpinan, TPID mingguan, dan Forum SDI 2026</span>
    </div>
    <div class="card-grid">
      {#each priorityCards as item (item.slug)}<ArticleCard {item} />{/each}
    </div>
  </section>

  <section class="wave-section">
    <div class="wave-header">
      <h2>Paket 5 Klaster OPD &amp; 4 Desa Cantik</h2>
      <span class="wave-sub">Menyandingkan indikator sektoral dengan lampiran bukti dukung pembinaan</span>
    </div>
    <div class="card-grid">
      {#each opdDesaCards as item (item.slug)}<ArticleCard {item} />{/each}
    </div>
  </section>

  <section class="wave-section">
    <div class="wave-header">
      <h2>Templat Tata Kelola Data &amp; Kerja Sama</h2>
      <span class="wave-sub">Dokumen siap pakai bagi Walidata Diskominfo dan 23 OPD Produsen Data</span>
    </div>
    <div class="card-grid">
      {#each govCards as item (item.slug)}<ArticleCard {item} />{/each}
    </div>
  </section>

  <details class="team-drawer">
    <summary>
      <span><strong>Ruang Tim Pembina &amp; Pakar</strong> — {expertCards.length} Draf Pengisian Konteks Indikator &amp; Peta Sponsor</span>
      <Badge tone="warn">Khusus Tim BPS &amp; Pengampu</Badge>
    </summary>
    <div class="team-drawer-body">
      <p class="wave-sub" style="margin: 0 0 1rem;">
        Draf kerja internal menunggu pengisian konteks lapangan pakar BPS &amp; OPD pengampu. Pantau seluruh progres di <Link href="/peta-jalan">Ruang Kendali Peta Jalan</Link> atau <Link href="/timeline">Timeline Jira</Link>.
      </p>
      <div class="card-grid">
        {#each expertCards as item (item.slug)}<ArticleCard {item} />{/each}
      </div>
    </div>
  </details>
</section>
