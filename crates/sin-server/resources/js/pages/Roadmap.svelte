<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import PenLine from "lucide-svelte/icons/pen-line";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import KpiStrip from "@/components/ui/KpiStrip.svelte";
  import FeedbackForm from "@/components/ui/FeedbackForm.svelte";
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
    prefill = `[${item.id}] ${item.title} — Pembaruan progres: `;
    document.getElementById("konfirmasi")?.scrollIntoView({ behavior: "smooth" });
  }
</script>

<AppShell title="Ruang Kendali Peta Jalan · Kabupaten Mempawah" activePath="/peta-jalan" activeRole={roleFilter}>
  <main class="container">
    <section class="hero">
      <div class="hero-kicker">Ruang Kendali Tim · Sumber Tunggal Terverifikasi ({updated})</div>
      <h1>Peta Jalan Eksekusi — Tugas Manusia, Kolaborasi, &amp; Sistem</h1>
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
        <div style="display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:0.5rem;">
          <strong>Kemajuan Keseluruhan: {done_count} dari {total_items} fase selesai ({done_pct}%)</strong>
          <Badge tone="warn">{p0_count} Fokus Kritis Des 2026</Badge>
        </div>
        <div class="progress-track" role="progressbar" aria-valuenow={done_pct} aria-valuemin={0} aria-valuemax={100}>
          <div class="progress-fill" style="width: {done_pct}%;"></div>
        </div>
      </div>

      <KpiStrip items={kpis} />
    </section>

    <section class="control-panel" aria-label="Saringan Peta Jalan">
      <div class="control-group">
        <div class="control-label">Pelaksana &amp; Status</div>
        <div class="filter-bar">
          {#each execOptions as ex (ex.key)}
            <button type="button" class="filter-chip" aria-pressed={execFilter === ex.key} onclick={() => { execFilter = ex.key; }}>
              {ex.label} ({execCountMap[ex.key] ?? 0})
            </button>
          {/each}
        </div>
      </div>

      <div class="control-row">
        <div class="control-group">
          <label class="control-label" for="rm-tier">Prioritas</label>
          <select id="rm-tier" class="control-select" bind:value={tierFilter}>
            <option value="all">Semua Prioritas</option>
            {#each tierOptions as tr (tr.key)}
              <option value={tr.key}>
                {tr.label}{tierCountMap[tr.key] !== undefined ? ` (${tierCountMap[tr.key]})` : ""}
              </option>
            {/each}
          </select>
        </div>
        <div class="control-group">
          <label class="control-label" for="rm-role">Peran Terlibat</label>
          <select id="rm-role" class="control-select" bind:value={roleFilter}>
            <option value="semua">Semua Peran</option>
            {#each roles as r (r.id)}<option value={r.id}>{r.short_label}</option>{/each}
          </select>
        </div>
        <div class="control-group control-group-grow">
          <label class="control-label" for="rm-q">Cari ID / Judul Fase</label>
          <input id="rm-q" type="search" class="control-input" bind:value={search} placeholder="Mis. PH-0019V, EPSS, Diskominfo, laporan..." />
        </div>
      </div>

      <div class="control-toggles">
        <label class="checkbox-pill">
          <input type="checkbox" bind:checked={onlyReady} />
          <span>Hanya tampilkan tugas yang siap dikerjakan (tidak terblokir prasyarat)</span>
        </label>
        <span class="wave-sub"><strong>{filtered.length}</strong> item ditampilkan</span>
      </div>
    </section>

    <section class="cal-list" aria-live="polite">
      {#each filtered as item (item.id)}
        <article
          class="cal-card"
          class:is-urgent={item.priority_group === "p0" && item.status !== "done"}
          class:is-done={item.status === "done"}
          animate:flip={{ duration: 220 }}
          transition:fade={{ duration: 120 }}
        >
          <div class="cal-card-head">
            <div class="card-meta" style="margin:0;">
              <Badge tone={item.status === "done" ? "ok" : item.priority_group === "p0" ? "warn" : "neutral"}>{item.id} · {item.priority_tier}</Badge>
              <Badge tone={item.executor_key === "human" ? "warn" : item.executor_key === "hybrid" ? "ok" : "neutral"}>{item.executor_human_label}</Badge>
              <Badge tone={item.status === "done" || item.is_ready ? "ok" : "neutral"}>
                {item.status === "done" ? "Selesai" : item.is_ready ? "Siap dikerjakan" : "Menunggu prasyarat"}
              </Badge>
            </div>
            {#if item.gate}<span class="mono" style="font-size:0.74rem; color:var(--ink-muted);">Gerbang: {item.gate}</span>{/if}
          </div>
          <h2 class="cal-card-title">{item.title}</h2>
          <p class="cal-note">{item.description}</p>
          {#if item.unmet_dependencies.length > 0}
            <div style="font-size:0.86rem; color:var(--ink-secondary); margin-bottom:0.55rem;">
              <strong>Menunggu penyelesaian:</strong> {item.unmet_dependencies.join(", ")}
            </div>
          {/if}
          {#if item.next_actions.length > 0}
            <ul style="margin:0 0 0.7rem; padding-left:1.2rem; font-size:0.86rem; color:var(--ink-secondary);">
              {#each item.next_actions as act}<li>{act}</li>{/each}
            </ul>
          {/if}
          <div class="cal-card-foot">
            <div style="display:flex; gap:0.4rem; flex-wrap:wrap; align-items:center;">
              {#if item.related_url}
                {#if item.related_url.startsWith("/deck/")}
                  <a href={item.related_url} class="btn btn-teal btn-compact">{item.related_label}</a>
                {:else}
                  <Link href={item.related_url} class="btn btn-teal btn-compact">{item.related_label}</Link>
                {/if}
              {/if}
              {#each item.role_labels as rl}<Badge tone="neutral">{rl}</Badge>{/each}
            </div>
            {#if item.status !== "done"}
              <button type="button" class="btn btn-compact" onclick={() => onLogProgress(item)}>
                <PenLine size={14} /><span>Catat Progres</span>
              </button>
            {/if}
          </div>
        </article>
      {:else}
        <p class="empty-state">Tidak ada item peta jalan yang cocok dengan saringan saat ini.</p>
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
      placeholder="Contoh: [PH-0019V] Paparan 14 slide sudah diuji dengan Kepala BPS pada 10 Des 2026."
      submitLabel="Simpan Catatan Progres"
      feedbackCount={roadmap_feedback_count}
    />
  </main>
</AppShell>
