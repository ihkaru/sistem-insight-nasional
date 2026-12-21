<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import AppShell from "@/components/layout/AppShell.svelte";
  import { Badge, EmptyState, FeedbackForm, KpiStrip } from "@/components/ui";
  import { RoadmapCard, RoadmapFilterBar } from "@/components/roadmap";
  import { currentTaxonomy, normalizeRole } from "@/lib/roles";
  import type { RoadmapItem, RoleOption } from "@/lib/types";

  interface Props {
    updated: string;
    active_role: string;
    total_items: number;
    done_count: number;
    todo_count: number;
    done_pct: number;
    p0_count: number;
    human_todo_count: number;
    hybrid_todo_count: number;
    agent_todo_count: number;
    human_ready_count: number;
    hybrid_ready_count: number;
    agent_ready_count: number;
    roles: RoleOption[];
    items: RoadmapItem[];
    roadmap_feedback_count: number;
  }

  let {
    updated,
    active_role,
    total_items,
    done_count,
    todo_count,
    done_pct,
    p0_count,
    human_todo_count,
    hybrid_todo_count,
    agent_todo_count,
    human_ready_count,
    hybrid_ready_count,
    agent_ready_count,
    roles,
    items,
    roadmap_feedback_count,
  }: Props = $props();

  let execFilter = $state("todo_all");
  let tierFilter = $state("all");
  let roleFilter = $state("semua");
  let search = $state("");
  let onlyReady = $state(false);
  let prefill = $state("");

  $effect(() => {
    roleFilter = normalizeRole(active_role) || "semua";
  });

  const filtered = $derived(
    items.filter((item) => {
      if (execFilter === "todo_all" && item.status === "done") return false;
      if (execFilter === "done" && item.status !== "done") return false;
      if (["human", "hybrid", "agent"].includes(execFilter)) {
        if (item.status === "done" || item.executor_key !== execFilter) return false;
      }
      if (tierFilter !== "all" && item.priority_group !== tierFilter) return false;
      if (roleFilter !== "semua" && !item.roles.includes(roleFilter)) return false;
      if (onlyReady && !item.is_ready) return false;
      const q = search.trim().toLowerCase();
      if (q) {
        const hay = `${item.id} ${item.title} ${item.description} ${item.priority_tier}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    })
  );

  const tax = $derived(currentTaxonomy());
  const execOptions = $derived(tax?.roadmap_executors ?? []);
  const tierOptions = $derived(tax?.roadmap_tiers ?? []);
  const execCountMap = $derived<Record<string, number>>({
    todo_all: todo_count,
    human: human_todo_count,
    hybrid: hybrid_todo_count,
    agent: agent_todo_count,
    done: done_count,
  });
  const tierCountMap = $derived<Record<string, number>>({ p0: p0_count });

  const kpis = $derived([
    { label: "Tugas Manusia (Belum)", value: human_todo_count, note: `${human_ready_count} siap dikerjakan sekarang` },
    { label: "Kolaborasi Tim + Sistem", value: hybrid_todo_count, note: `${hybrid_ready_count} siap dikerjakan sekarang` },
    { label: "Otomatis Sistem (Belum)", value: agent_todo_count, note: `${agent_ready_count} siap dikerjakan` },
    { label: "Catatan Progres Web", value: roadmap_feedback_count, note: "Tersimpan permanen di basis data" },
  ]);

  function onLogProgress(item: RoadmapItem) {
    prefill = `[${item.id}] ${item.title} · Pembaruan progres: `;
    document.getElementById("konfirmasi")?.scrollIntoView({ behavior: "smooth" });
  }

  function resetFilters() {
    execFilter = "todo_all";
    tierFilter = "all";
    roleFilter = "semua";
    search = "";
    onlyReady = false;
  }
</script>

<AppShell title="Ruang Kendali Peta Jalan · Kabupaten Mempawah" activePath="/peta-jalan" activeRole={roleFilter}>
  <main class="container">
    <section class="hero">
      <div class="hero-kicker">Ruang Kendali Tim · Sumber Tunggal Terverifikasi ({updated})</div>
      <h1>Peta Jalan Eksekusi · Tugas Manusia, Kolaborasi, &amp; Sistem</h1>
      <p class="hero-lead">
        Membaca langsung berkas tunggal <strong>roadmap</strong> yang sama dengan CLI <code>sin todo</code>, agar progres menjelang <strong>31 Desember 2026</strong> selalu sinkron di ponsel maupun laptop.
      </p>
      <div class="masthead-actions">
        <Link href={roleFilter === "semua" ? "/timeline" : `/timeline?peran=${roleFilter}`} class="btn btn-teal">
          <GanttChartSquare size={15} />
          <span>Lihat dalam Timeline Jira</span>
        </Link>
      </div>

      <div class="progress-banner">
        <div class="rm-progress-head">
          <strong>Kemajuan Keseluruhan: {done_count} dari {total_items} fase selesai ({done_pct}%)</strong>
          <Badge tone="warn">{p0_count} Fokus Kritis Des 2026</Badge>
        </div>
        <div class="progress-track" role="progressbar" aria-valuenow={done_pct} aria-valuemin={0} aria-valuemax={100}>
          <div class="progress-fill" style="width: {done_pct}%;"></div>
        </div>
      </div>

      <KpiStrip items={kpis} />
    </section>

    <RoadmapFilterBar
      {execOptions}
      {tierOptions}
      {execCountMap}
      {tierCountMap}
      {roles}
      {execFilter}
      {tierFilter}
      {roleFilter}
      {search}
      {onlyReady}
      matchedCount={filtered.length}
      onExecChange={(v) => { execFilter = v; }}
      onTierChange={(v) => { tierFilter = v; }}
      onRoleChange={(v) => { roleFilter = v; }}
      onSearchChange={(v) => { search = v; }}
      onOnlyReadyChange={(v) => { onlyReady = v; }}
    />

    <section class="cal-list" aria-live="polite">
      {#each filtered as item (item.id)}
        <div animate:flip={{ duration: 220 }} transition:fade={{ duration: 120 }}>
          <RoadmapCard {item} {onLogProgress} />
        </div>
      {:else}
        <EmptyState
          title="Tidak ada item peta jalan yang cocok dengan saringan saat ini."
          description="Ubah kata kunci pencarian, pelaksana, atau reset saringan untuk melihat seluruh fase."
          actionLabel="Reset Saringan"
          onAction={resetFilters}
        />
      {/each}
    </section>

    <FeedbackForm
      slug="peta-jalan"
      surface="roadmap"
      heading="Catat Progres Lapangan atau Keputusan Tim"
      intro="Laporkan hasil obrolan dengan Kepala BPS, Bapperida, Diskominfo, OPD, atau Desa langsung dari sini."
      showVerdict={false}
      defaultVerdict="tambah_konteks"
      prefillComment={prefill}
      placeholder="Contoh: [PH-0016] Lampiran kesepakatan data e-Walidata sudah diterima pada pertemuan Diskominfo."
      submitLabel="Simpan Catatan Progres"
      feedbackCount={roadmap_feedback_count}
    />
  </main>
</AppShell>

<style>
  .rm-progress-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
</style>
