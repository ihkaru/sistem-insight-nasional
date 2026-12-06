<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import LayoutGrid from "lucide-svelte/icons/layout-grid";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import CalendarDays from "lucide-svelte/icons/calendar-days";
  import Badge from "@/components/ui/Badge.svelte";
  import KpiStrip from "@/components/ui/KpiStrip.svelte";
  import type { LiveMacroStrip, RoleOption } from "@/lib/types";

  interface Props {
    macro: LiveMacroStrip;
    roles: RoleOption[];
    totalArticles: number;
    totalEvents: number;
    onSelectRole: (roleId: string) => void;
  }

  let { macro, roles, totalArticles, totalEvents, onSelectRole }: Props = $props();

  const kpis = $derived([
    { label: "Ekonomi TW I 2026", value: macro.pdrb_q1_yoy, note: `Peringkat #2 Kalbar · ${macro.pdrb_q1_adhb}` },
    { label: "Pengangguran (2026)", value: macro.tpt_2026, note: "Target RPJMD 2026: 6,42%" },
    { label: "Kemiskinan (2025)", value: macro.kemiskinan_2025, note: "Target RPJMD 2025: 4,80%" },
    { label: "IPM Mempawah (2026)", value: macro.ipm_2026, note: "Harapan hidup 75,13 tahun" },
  ]);
</script>

<section class="role-gateway" aria-labelledby="gateway-heading" in:fly={{ y: 10, duration: 220 }}>
  <div class="hero-kicker">Kabupaten Mempawah · Data Resmi Terverifikasi · {macro.doctor_badge}</div>
  <h1 id="gateway-heading">Anda membuka portal ini sebagai siapa?</h1>
  <p class="hero-lead">
    Pilih peran Anda agar bahan bacaan, grafik resmi, timeline, dan jadwal langsung menyesuaikan fokus Anda — tanpa perlu menyaring seluruh daftar dokumen. Dapat diganti kapan saja.
  </p>

  <div class="role-grid" aria-label="Pilihan Peran Pengguna">
    {#each roles as r (r.id)}
      <button type="button" class="role-card" onclick={() => onSelectRole(r.id)}>
        <div class="role-card-top">
          <span class="role-card-title">{r.label}</span>
          <ArrowRight size={18} color="var(--brand-teal)" />
        </div>
        <p class="role-card-tagline">{r.tagline}</p>
        <div class="role-card-foot">
          <span class="role-card-hint">{r.audience_hint}</span>
          <Badge tone="neutral">{r.article_count} bahan · {r.event_count} jadwal</Badge>
        </div>
      </button>
    {/each}
  </div>

  <div class="overview-entry">
    <div>
      <strong>Ingin melihat gambaran besar keseluruhan?</strong>
      <p>
        Tampilkan seluruh {totalArticles} bahan, paparan utama 14 slide, grafik makro, timeline Jira, serta kalender {totalEvents} jadwal lintas peran.
      </p>
    </div>
    <div class="masthead-actions">
      <button type="button" class="btn btn-teal" onclick={() => onSelectRole("semua")}>
        <LayoutGrid size={15} />
        <span>Lihat Gambaran Besar Keseluruhan</span>
      </button>
      <Link href="/timeline" class="btn">
        <GanttChartSquare size={15} />
        <span>Timeline Jira</span>
      </Link>
      <Link href="/kalender" class="btn btn-quiet">
        <CalendarDays size={15} />
        <span>Kalender ({totalEvents})</span>
      </Link>
    </div>
  </div>

  <KpiStrip items={kpis} ariaLabel="Sekilas Indikator Makro Mempawah" />
</section>
