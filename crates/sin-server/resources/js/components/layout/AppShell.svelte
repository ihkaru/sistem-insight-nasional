<script lang="ts">
  import type { Snippet } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import Sun from "lucide-svelte/icons/sun";
  import Moon from "lucide-svelte/icons/moon";
  import CalendarDays from "lucide-svelte/icons/calendar-days";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import ListChecks from "lucide-svelte/icons/list-checks";
  import Presentation from "lucide-svelte/icons/presentation";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Layers from "lucide-svelte/icons/layers";
  import Home from "lucide-svelte/icons/home";
  import ScopeRibbon from "@/components/layout/ScopeRibbon.svelte";
  import SiteFooter from "@/components/layout/SiteFooter.svelte";
  import { loadSavedRole, toggleColorTheme, withRoleHref } from "@/lib/roles";

  interface Props {
    title?: string;
    activePath?: string;
    activeRole?: string;
    wide?: boolean;
    children: Snippet;
  }

  let {
    title = "Sistem Insight Nasional · Lokus Kab. Mempawah",
    activePath = "/",
    activeRole = "",
    wide = false,
    children,
  }: Props = $props();

  let theme = $state<"light" | "dark">(
    typeof document !== "undefined" && document.documentElement.getAttribute("data-theme") === "dark"
      ? "dark"
      : "light"
  );

  const effectiveRole = $derived(activeRole || loadSavedRole());

  function onToggleTheme() {
    theme = toggleColorTheme();
  }
</script>

<svelte:head>
  <title>{title}</title>
</svelte:head>

<header class="masthead">
  <div class="masthead-inner" class:is-wide={wide}>
    <Link href="/" class="brand">
      <span class="brand-title">Sistem Insight Nasional</span>
      <span class="brand-sub">Platform Nasional · Lokus Aktif: Mempawah</span>
    </Link>

    <nav class="masthead-actions" aria-label="Navigasi Utama">
      <Link href="/" class="btn btn-quiet btn-compact {activePath === '/' ? 'is-active' : ''}">
        <Home size={15} />
        <span>Beranda</span>
      </Link>
      <Link
        href="/kesejahteraan"
        class="btn btn-quiet btn-compact {activePath === '/kesejahteraan' ? 'is-active' : ''}"
      >
        <HeartPulse size={15} />
        <span>Kesejahteraan</span>
      </Link>
      <Link
        href={withRoleHref("/timeline", effectiveRole)}
        class="btn btn-quiet btn-compact {activePath === '/timeline' ? 'is-active' : ''}"
      >
        <GanttChartSquare size={15} />
        <span>Timeline</span>
      </Link>
      <Link
        href={withRoleHref("/kalender", effectiveRole)}
        class="btn btn-quiet btn-compact {activePath === '/kalender' ? 'is-active' : ''}"
      >
        <CalendarDays size={15} />
        <span>Kalender</span>
      </Link>
      <a href="/deck/indikator-strategis" class="btn btn-quiet btn-compact">
        <Presentation size={15} />
        <span>Paparan</span>
      </a>
      <Link
        href={withRoleHref("/peta-jalan", effectiveRole)}
        class="btn btn-quiet btn-compact {activePath === '/peta-jalan' ? 'is-active' : ''}"
      >
        <ListChecks size={15} />
        <span>Peta Jalan</span>
      </Link>
      <Link
        href="/arsitektur"
        class="btn btn-quiet btn-compact {activePath === '/arsitektur' ? 'is-active' : ''}"
      >
        <Layers size={15} />
        <span>Arsitektur</span>
      </Link>
      <button type="button" class="btn btn-quiet btn-compact" onclick={onToggleTheme} aria-label="Ganti Tema">
        {#if theme === "dark"}
          <Sun size={15} />
        {:else}
          <Moon size={15} />
        {/if}
        <span>Tema</span>
      </button>
    </nav>
  </div>
</header>

<ScopeRibbon {activePath} {wide} />

{@render children()}

<SiteFooter />
