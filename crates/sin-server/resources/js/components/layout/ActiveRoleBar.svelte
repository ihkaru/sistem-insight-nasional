<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import Copy from "lucide-svelte/icons/copy";
  import Check from "lucide-svelte/icons/check";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import LayoutGrid from "lucide-svelte/icons/layout-grid";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import CalendarDays from "lucide-svelte/icons/calendar-days";
  import { copyShareUrl, roleLabel, withRoleHref } from "@/lib/roles";

  interface Props {
    activeRole: string;
    onChangeRole: () => void;
    onSelectOverview: () => void;
  }

  let { activeRole, onChangeRole, onSelectOverview }: Props = $props();
  let copied = $state(false);

  const label = $derived(roleLabel(activeRole));

  async function onCopy() {
    const url = new URL(window.location.origin + "/");
    if (activeRole) url.searchParams.set("peran", activeRole);
    const ok = await copyShareUrl(url.toString());
    if (ok) {
      copied = true;
      setTimeout(() => { copied = false; }, 1800);
    }
  }
</script>

<section class="role-active-bar" aria-label="Peran Tampilan Aktif" transition:fly={{ y: -6, duration: 180 }}>
  <div class="role-active-meta">
    <span class="role-active-label">Fokus tampilan:</span>
    <strong>{label}</strong>
  </div>
  <div class="role-active-actions">
    <button type="button" class="btn btn-quiet btn-compact" onclick={onChangeRole}>
      <RefreshCw size={14} />
      <span>Ganti Peran</span>
    </button>
    {#if activeRole !== "semua"}
      <button type="button" class="btn btn-quiet btn-compact" onclick={onSelectOverview}>
        <LayoutGrid size={14} />
        <span>Gambaran Besar</span>
      </button>
    {/if}
    <Link href={withRoleHref("/timeline", activeRole)} class="btn btn-quiet btn-compact">
      <GanttChartSquare size={14} />
      <span>Timeline</span>
    </Link>
    <Link href={withRoleHref("/kalender", activeRole)} class="btn btn-quiet btn-compact">
      <CalendarDays size={14} />
      <span>Kalender</span>
    </Link>
    <button type="button" class="btn btn-compact" onclick={onCopy}>
      {#if copied}
        <Check size={14} />
        <span>Tersalin</span>
      {:else}
        <Copy size={14} />
        <span>Salin Tautan</span>
      {/if}
    </button>
  </div>
</section>
