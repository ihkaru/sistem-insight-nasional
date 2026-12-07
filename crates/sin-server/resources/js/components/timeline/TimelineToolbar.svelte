<script lang="ts">
  import Search from "lucide-svelte/icons/search";
  import Crosshair from "lucide-svelte/icons/crosshair";
  import Columns3 from "lucide-svelte/icons/columns-3";
  import List from "lucide-svelte/icons/list";
  import Copy from "lucide-svelte/icons/copy";
  import Check from "lucide-svelte/icons/check";
  import type { RoleOption } from "@/lib/types";
  import type { ZoomPreset } from "@/lib/timeline-math";
  import { copyShareUrl, currentTaxonomy } from "@/lib/roles";

  interface Props {
    roles: RoleOption[];
    availableLabels: string[];
    selectedRole: string;
    selectedSource: string;
    selectedLabel: string;
    zoom: ZoomPreset;
    search: string;
    hideDone: boolean;
    onlyConfirm: boolean;
    viewMode: "gantt" | "agenda";
    visibleCount: number;
    totalCount: number;
    onRoleChange: (role: string) => void;
    onSourceChange: (src: string) => void;
    onViewModeChange: (mode: "gantt" | "agenda") => void;
    onJumpToday: () => void;
  }

  let {
    roles,
    availableLabels,
    selectedRole = $bindable(),
    selectedSource = $bindable(),
    selectedLabel = $bindable(),
    zoom = $bindable(),
    search = $bindable(),
    hideDone = $bindable(),
    onlyConfirm = $bindable(),
    viewMode,
    visibleCount,
    totalCount,
    onRoleChange,
    onSourceChange,
    onViewModeChange,
    onJumpToday,
  }: Props = $props();

  let copied = $state(false);
  const sourceOptions = $derived(currentTaxonomy()?.timeline_sources ?? []);

  async function onCopy() {
    const ok = await copyShareUrl(window.location.href);
    if (ok) {
      copied = true;
      setTimeout(() => { copied = false; }, 1600);
    }
  }
</script>

<section class="tl-toolbar" aria-label="Filter dan Kontrol Timeline">
  <div class="tl-toolbar-row" role="group" aria-label="Saring Peran Timeline">
    <button
      type="button"
      class="filter-chip"
      aria-pressed={selectedRole === "semua"}
      onclick={() => onRoleChange("semua")}
    >
      Semua Peran
    </button>
    {#each roles as r (r.id)}
      <button
        type="button"
        class="filter-chip"
        aria-pressed={selectedRole === r.id}
        onclick={() => onRoleChange(r.id)}
      >
        {r.short_label}
      </button>
    {/each}
  </div>

  <div class="tl-toolbar-row">
    <div class="tl-search" style="position: relative;">
      <Search size={15} style="position:absolute; left:0.7rem; top:50%; transform:translateY(-50%); color:var(--ink-muted);" />
      <input
        type="search"
        class="control-input"
        style="padding-left: 2.2rem;"
        bind:value={search}
        placeholder="Cari ID, judul, dasar hukum, label, atau OPD..."
        aria-label="Cari di timeline"
      />
    </div>

    <select
      class="control-select"
      style="width: auto; min-width: 165px;"
      value={selectedSource}
      onchange={(e) => onSourceChange(e.currentTarget.value)}
      aria-label="Filter Sumber"
    >
      <option value="all">Semua Sumber</option>
      {#each sourceOptions as so (so.key)}
        <option value={so.key}>{so.label}</option>
      {/each}
    </select>

    <button
      type="button"
      class="filter-chip"
      aria-pressed={selectedSource === "calendar"}
      onclick={() => onSourceChange(selectedSource === "calendar" ? "all" : "calendar")}
    >
      Jadwal Resmi (Kalender)
    </button>

    <select class="control-select" style="width: auto; min-width: 175px;" bind:value={selectedLabel} aria-label="Filter Label">
      <option value="all">Semua Label</option>
      {#each availableLabels as lbl (lbl)}
        <option value={lbl}>{lbl}</option>
      {/each}
    </select>

    <div role="group" aria-label="Skala Waktu" style="display:flex; gap:0.3rem;">
      <button type="button" class="btn btn-compact {zoom === '90d' ? 'btn-teal' : 'btn-quiet'}" onclick={() => { zoom = "90d"; }}>90 Hari</button>
      <button type="button" class="btn btn-compact {zoom === 'months' ? 'btn-teal' : 'btn-quiet'}" onclick={() => { zoom = "months"; }}>Bulan</button>
      <button type="button" class="btn btn-compact {zoom === 'quarters' ? 'btn-teal' : 'btn-quiet'}" onclick={() => { zoom = "quarters"; }}>Kuartal</button>
    </div>

    <button type="button" class="btn btn-compact" onclick={onJumpToday}>
      <Crosshair size={14} />
      <span>Hari Ini</span>
    </button>
  </div>

  <div class="tl-toolbar-row" style="justify-content: space-between;">
    <div style="display:flex; align-items:center; gap:0.85rem; flex-wrap:wrap;">
      <label class="checkbox-pill">
        <input type="checkbox" bind:checked={hideDone} />
        <span>Sembunyikan selesai</span>
      </label>
      <label class="checkbox-pill">
        <input type="checkbox" bind:checked={onlyConfirm} />
        <span>Hanya perlu konfirmasi lokal</span>
      </label>
      <div role="group" aria-label="Mode Tampilan" style="display:flex; gap:0.3rem;">
        <button
          type="button"
          class="btn btn-compact {viewMode === 'gantt' ? 'btn-teal' : 'btn-quiet'}"
          onclick={() => onViewModeChange("gantt")}
        >
          <Columns3 size={14} />
          <span>Gantt</span>
        </button>
        <button
          type="button"
          class="btn btn-compact {viewMode === 'agenda' ? 'btn-teal' : 'btn-quiet'}"
          onclick={() => onViewModeChange("agenda")}
        >
          <List size={14} />
          <span>Daftar Agenda</span>
        </button>
      </div>
    </div>

    <div class="tl-legend">
      <span><span class="tl-dot" style="background: var(--bar-calendar);"></span>Jadwal Resmi</span>
      <span><span class="tl-dot" style="background: var(--bar-human);"></span>Manusia</span>
      <span><span class="tl-dot" style="background: var(--bar-hybrid);"></span>Kolaborasi</span>
      <span><span class="tl-dot" style="background: var(--bar-agent);"></span>Sistem</span>
      <strong>{visibleCount}/{totalCount} item</strong>
      <button type="button" class="btn btn-quiet btn-compact" onclick={onCopy}>
        {#if copied}<Check size={13} /><span>Tersalin</span>{:else}<Copy size={13} /><span>Salin Link</span>{/if}
      </button>
    </div>
  </div>
</section>
