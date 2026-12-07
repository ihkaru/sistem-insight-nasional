<script lang="ts">
  import { onMount } from "svelte";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import TimelineToolbar from "@/components/timeline/TimelineToolbar.svelte";
  import TimelineGrid from "@/components/timeline/TimelineGrid.svelte";
  import TimelineMobileList from "@/components/timeline/TimelineMobileList.svelte";
  import TimelineDrawer from "@/components/timeline/TimelineDrawer.svelte";
  import { normalizeRole, persistRole } from "@/lib/roles";
  import {
    buildTimelineScale,
    sortTimelineEarliestDeadline,
    type ZoomPreset,
  } from "@/lib/timeline-math";
  import type { RoleOption, TimelineItem } from "@/lib/types";

  interface Props {
    active_role: string;
    initial_source?: string;
    initial_view?: string;
    as_of: string;
    total_items: number;
    available_labels: string[];
    roles: RoleOption[];
    items: TimelineItem[];
    timeline_feedback_count: number;
  }

  let {
    active_role,
    initial_source = "all",
    initial_view = "gantt",
    as_of,
    total_items,
    available_labels,
    roles,
    items,
    timeline_feedback_count,
  }: Props = $props();

  let selectedRole = $state("semua");
  let selectedSource = $state("all");
  let selectedLabel = $state("all");
  let zoom = $state<ZoomPreset>("months");
  let search = $state("");
  let hideDone = $state(true);
  let onlyConfirm = $state(false);
  let viewMode = $state<"gantt" | "agenda">("gantt");
  let activeItem = $state<TimelineItem | null>(null);
  let boardEl = $state<HTMLDivElement | null>(null);

  $effect(() => {
    selectedRole = normalizeRole(active_role) || "semua";
  });
  $effect(() => {
    selectedSource = initial_source || "all";
  });
  $effect(() => {
    viewMode = initial_view === "agenda" ? "agenda" : "gantt";
  });

  const scale = $derived(buildTimelineScale(zoom, as_of));

  const filteredAll = $derived(
    sortTimelineEarliestDeadline(
      items.filter((it) => {
        if (hideDone && it.status === "done") return false;
        if (selectedRole !== "semua" && !it.roles.includes(selectedRole)) return false;
        if (selectedSource !== "all" && it.source_kind !== selectedSource) return false;
        if (selectedLabel !== "all" && !it.labels.includes(selectedLabel)) return false;
        if (onlyConfirm && !it.needs_local_confirmation) return false;
        const q = search.trim().toLowerCase();
        if (q) {
          const hay = `${it.id} ${it.title} ${it.summary} ${it.labels.join(" ")} ${it.role_labels.join(" ")} ${it.legal_basis.join(" ")}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      })
    )
  );

  const scheduled = $derived(filteredAll.filter((it) => it.end_date !== null));
  const unscheduled = $derived(filteredAll.filter((it) => it.end_date === null));

  function onRoleChange(roleId: string) {
    selectedRole = roleId;
    persistRole(roleId === "semua" ? "" : roleId, true);
  }

  function updateQueryParam(key: string, val: string, defaultVal: string) {
    if (typeof window === "undefined") return;
    const url = new URL(window.location.href);
    if (!val || val === defaultVal) url.searchParams.delete(key);
    else url.searchParams.set(key, val);
    window.history.replaceState(null, "", url.pathname + url.search);
  }

  function onSourceChange(src: string) {
    selectedSource = src;
    updateQueryParam("sumber", src, "all");
  }

  function onViewModeChange(mode: "gantt" | "agenda") {
    viewMode = mode;
    updateQueryParam("tampilan", mode, "gantt");
  }

  function jumpToday() {
    if (!boardEl || scale.todayPct === null) return;
    const trackWidth = Math.max(0, boardEl.scrollWidth - 340);
    const target = Math.max(0, (scale.todayPct / 100) * trackWidth - 160);
    boardEl.scrollTo({ left: target, behavior: "smooth" });
  }

  onMount(() => {
    setTimeout(jumpToday, 120);
  });
</script>

<AppShell title="Timeline & Jadwal Lintas Peran · Kabupaten Mempawah" activePath="/timeline" activeRole={selectedRole} wide={true}>
  <main class="tl-page">
    <header class="tl-head">
      <div>
        <div class="hero-kicker">
          Garis Waktu &amp; Kalender Terpadu (Acuan {as_of}) · Urut Tenggat Akhir ↑ lalu Mulai ↑
        </div>
        <h1>Timeline &amp; Jadwal Eksekusi Kabupaten Mempawah</h1>
      </div>
      <div class="card-meta" style="margin:0;">
        <Badge tone="ok">{scheduled.length} terjadwal</Badge>
        <Badge tone="neutral">{unscheduled.length} menunggu gerbang / penetapan</Badge>
        <Badge tone="warn">{timeline_feedback_count} catatan lapangan</Badge>
      </div>
    </header>

    <TimelineToolbar
      {roles}
      availableLabels={available_labels}
      bind:selectedRole
      bind:selectedSource
      bind:selectedLabel
      bind:zoom
      bind:search
      bind:hideDone
      bind:onlyConfirm
      {viewMode}
      visibleCount={filteredAll.length}
      totalCount={total_items}
      {onRoleChange}
      {onSourceChange}
      {onViewModeChange}
      onJumpToday={jumpToday}
    />

    {#if scheduled.length > 0}
      <TimelineGrid
        items={scheduled}
        {scale}
        forceScroll={viewMode === "gantt"}
        hiddenDesktop={viewMode === "agenda"}
        bind:boardEl
        onSelect={(it) => { activeItem = it; }}
      />
      <TimelineMobileList
        items={scheduled}
        hidden={viewMode === "gantt"}
        showAgendaDesktop={viewMode === "agenda"}
        onSelect={(it) => { activeItem = it; }}
      />
    {:else}
      <p class="empty-state">Tidak ada item terjadwal yang cocok dengan kombinasi saringan saat ini.</p>
    {/if}

    {#if unscheduled.length > 0}
      <details class="team-drawer tl-unscheduled">
        <summary>
          <span><strong>Menunggu Penetapan Tanggal / Terkunci Gerbang A1–A3</strong> ({unscheduled.length} item)</span>
          <Badge tone="neutral">Tanpa tanggal pasti — jujur tanpa proyeksi fiktif</Badge>
        </summary>
        <div class="team-drawer-body">
          <div class="mini-cal-grid">
            {#each unscheduled as item (item.id)}
              <button type="button" class="tl-mcard" onclick={() => { activeItem = item; }}>
                <div class="card-meta">
                  <Badge tone="neutral">{item.id}</Badge>
                  <Badge tone="warn">{item.source_label}</Badge>
                  {#if item.gate}<Badge tone="neutral">{item.gate}</Badge>{/if}
                </div>
                <div class="tl-row-title">{item.title}</div>
                <div class="card-audience" style="margin-top:0.4rem;">{item.role_labels.join(", ")}</div>
              </button>
            {/each}
          </div>
        </div>
      </details>
    {/if}

    <TimelineDrawer item={activeItem} onClose={() => { activeItem = null; }} />
  </main>
</AppShell>
