<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import CalendarDays from "lucide-svelte/icons/calendar-days";
  import ListChecks from "lucide-svelte/icons/list-checks";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import Badge from "@/components/ui/Badge.svelte";
  import ChartFigure from "@/components/ui/ChartFigure.svelte";
  import ArticleCard from "@/components/ui/ArticleCard.svelte";
  import type { EditorialCard, HomeCalendarSnippet, HomeRoleChart, RoleOption } from "@/lib/types";

  interface Props {
    activeRole: string;
    roleMeta: RoleOption;
    charts: HomeRoleChart[];
    cards: EditorialCard[];
    upcomingEvents: HomeCalendarSnippet[];
  }

  let { activeRole, roleMeta, charts, cards, upcomingEvents }: Props = $props();

  const roleCharts = $derived(
    charts.filter((c) => c.roles_csv.split(",").includes(activeRole))
  );
  const roleCards = $derived(
    cards.filter((c) => c.roles.includes(activeRole))
  );
  const roleDeadlines = $derived(
    upcomingEvents.filter((e) => e.roles.includes(activeRole)).slice(0, 3)
  );
</script>

<section aria-label="Ruang Fokus Sesuai Peran" in:fly={{ y: 10, duration: 220 }}>
  <div class="role-banner">
    <div class="hero-kicker">Fokus Peran · {roleMeta.audience_hint}</div>
    <h1>{roleMeta.label}</h1>
    <p class="hero-lead">{roleMeta.tagline}</p>
    <div class="masthead-actions">
      {#if roleMeta.primary_cta_href.startsWith("/deck/")}
        <a href={roleMeta.primary_cta_href} class="btn btn-primary">{roleMeta.primary_cta_label}</a>
      {:else}
        <Link href={roleMeta.primary_cta_href} class="btn btn-primary">{roleMeta.primary_cta_label}</Link>
      {/if}
      <Link href={`/timeline?peran=${activeRole}`} class="btn btn-teal">
        <GanttChartSquare size={15} />
        <span>Timeline Peran Ini</span>
      </Link>
      <Link href={`/kalender?peran=${activeRole}`} class="btn">
        <CalendarDays size={15} />
        <span>{roleMeta.event_count} Jadwal</span>
      </Link>
      {#if activeRole === "bps" || activeRole === "walidata"}
        <Link href={`/peta-jalan?peran=${activeRole}`} class="btn btn-quiet">
          <ListChecks size={15} />
          <span>Peta Jalan</span>
        </Link>
      {/if}
    </div>
  </div>

  {#if roleCharts.length > 0}
    <section class="wave-section">
      <div class="wave-header">
        <h2>Grafik Utama untuk Peran Anda</h2>
        <span class="wave-sub">Disusun langsung dari data resmi terverifikasi</span>
      </div>
      <div class="chart-grid">
        {#each roleCharts as rc (rc.chart.id)}
          <ChartFigure chart={rc.chart} idPrefix="role-" />
        {/each}
      </div>
    </section>
  {/if}

  <section class="wave-section">
    <div class="wave-header">
      <h2>Bahan Prioritas untuk Peran Anda</h2>
      <span class="wave-sub">{roleCards.length} bahan paling relevan untuk {roleMeta.label}</span>
    </div>
    <div class="card-grid">
      {#each roleCards as item (item.slug)}
        <div animate:flip={{ duration: 220 }}>
          <ArticleCard {item} />
        </div>
      {/each}
    </div>
  </section>

  {#if roleDeadlines.length > 0}
    <section class="wave-section">
      <div class="wave-header">
        <h2>Jadwal &amp; Tenggat Terdekat</h2>
        <Link href={`/timeline?peran=${activeRole}`} class="wave-sub">Buka timeline lengkap →</Link>
      </div>
      <div class="mini-cal-grid">
        {#each roleDeadlines as ev (ev.id)}
          <article class="cal-card">
            <div class="card-meta">
              <Badge tone={ev.needs_local_confirmation ? "warn" : "ok"}>{ev.schedule_label}</Badge>
              <Badge tone="neutral">{ev.window_label}</Badge>
            </div>
            <h3 class="cal-card-title" style="font-size: 1.05rem;">{ev.title}</h3>
            <div class="cal-card-foot">
              <span class="card-audience" style="margin: 0;">{ev.verification_label}</span>
              {#if ev.primary_slug}
                <Link href={`/insight/${ev.primary_slug}`} class="btn btn-quiet btn-compact">
                  <span>{ev.primary_slug_label}</span>
                  <ArrowRight size={13} />
                </Link>
              {/if}
            </div>
          </article>
        {/each}
      </div>
    </section>
  {/if}
</section>
