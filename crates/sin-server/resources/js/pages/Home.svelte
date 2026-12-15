<script lang="ts">
  import { onMount } from "svelte";
  import AppShell from "@/components/layout/AppShell.svelte";
  import ActiveRoleBar from "@/components/layout/ActiveRoleBar.svelte";
  import RoleGateway from "@/components/home/RoleGateway.svelte";
  import RoleWorkspace from "@/components/home/RoleWorkspace.svelte";
  import OverviewWorkspace from "@/components/home/OverviewWorkspace.svelte";
  import { loadSavedRole, normalizeRole, persistRole } from "@/lib/roles";
  import type {
    EditorialCard,
    HomeCalendarSnippet,
    HomeRoleChart,
    LiveMacroStrip,
    RoleOption,
  } from "@/lib/types";

  interface Props {
    macro: LiveMacroStrip;
    active_role: string;
    roles: RoleOption[];
    role_charts: HomeRoleChart[];
    total_articles: number;
    total_events: number;
    roadmap_done: number;
    roadmap_total: number;
    roadmap_p0_count: number;
    all_cards: EditorialCard[];
    upcoming_events: HomeCalendarSnippet[];
  }

  let {
    macro,
    active_role,
    roles,
    role_charts,
    total_articles,
    total_events,
    roadmap_done,
    roadmap_total,
    roadmap_p0_count,
    all_cards,
    upcoming_events,
  }: Props = $props();

  let currentRole = $state("semua");
  let showGateway = $state(false);

  $effect(() => {
    const serverRole = normalizeRole(active_role);
    if (serverRole) {
      currentRole = serverRole;
      showGateway = false;
      persistRole(serverRole, false);
    }
  });

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    if (params.get("peran") === "pilih") {
      showGateway = true;
      return;
    }
    if (!normalizeRole(active_role)) {
      const saved = loadSavedRole();
      if (saved) currentRole = saved;
    }
  });

  const activeRoleMeta = $derived(roles.find((r) => r.id === currentRole) ?? null);

  function selectRole(roleId: string) {
    currentRole = normalizeRole(roleId) || "semua";
    showGateway = false;
    persistRole(currentRole, true);
    window.scrollTo({ top: 0, behavior: "smooth" });
  }

  function openGateway() {
    showGateway = true;
    window.scrollTo({ top: 0, behavior: "smooth" });
  }
</script>

<AppShell title="Portal Insight & Paparan Kebijakan · Kabupaten Mempawah" activePath="/" activeRole={currentRole}>
  <main class="container">
    {#if !showGateway && currentRole !== "semua"}
      <ActiveRoleBar
        activeRole={currentRole}
        onChangeRole={openGateway}
        onSelectOverview={() => selectRole("semua")}
      />
    {/if}

    {#if showGateway}
      <RoleGateway
        {macro}
        {roles}
        totalArticles={total_articles}
        totalEvents={total_events}
        onSelectRole={selectRole}
      />
    {:else if currentRole === "semua"}
      <OverviewWorkspace
        {macro}
        {roles}
        charts={role_charts}
        cards={all_cards}
        totalEvents={total_events}
        roadmapDone={roadmap_done}
        roadmapTotal={roadmap_total}
        roadmapP0={roadmap_p0_count}
        onSelectRole={selectRole}
      />
    {:else if activeRoleMeta}
      <RoleWorkspace
        activeRole={currentRole}
        roleMeta={activeRoleMeta}
        charts={role_charts}
        cards={all_cards}
        upcomingEvents={upcoming_events}
      />
    {/if}
  </main>
</AppShell>
