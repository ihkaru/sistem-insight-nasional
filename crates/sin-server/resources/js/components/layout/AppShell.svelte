<script lang="ts">
  import type { Snippet } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import Sun from "lucide-svelte/icons/sun";
  import Moon from "lucide-svelte/icons/moon";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import ListChecks from "lucide-svelte/icons/list-checks";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Activity from "lucide-svelte/icons/activity";
  import Compass from "lucide-svelte/icons/compass";
  import Layers from "lucide-svelte/icons/layers";
  import Scale from "lucide-svelte/icons/scale";
  import Home from "lucide-svelte/icons/home";
  import KeyRound from "lucide-svelte/icons/key-round";
  import ChevronDown from "lucide-svelte/icons/chevron-down";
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
    title = "Sistem Insight Nasional · Kab. Mempawah",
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
  const secondaryActive = $derived(
    ["/timeline", "/peta-jalan", "/api-docs", "/arsitektur"].includes(activePath)
  );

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
      <span class="brand-sub">Platform Nasional · Wilayah Pantauan: Mempawah</span>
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
        <span>Kesejahteraan &amp; DTSEN</span>
      </Link>
      <Link
        href="/kualitas-pertumbuhan"
        class="btn btn-quiet btn-compact {activePath === '/kualitas-pertumbuhan' ? 'is-active' : ''}"
      >
        <Activity size={15} />
        <span>Kualitas Pertumbuhan</span>
      </Link>
      <Link
        href="/kebijakan"
        class="btn btn-quiet btn-compact {activePath === '/kebijakan' ? 'is-active' : ''}"
      >
        <Compass size={15} />
        <span>Kebijakan</span>
      </Link>
      <Link
        href="/tata-kelola"
        class="btn btn-quiet btn-compact {activePath === '/tata-kelola' ? 'is-active' : ''}"
      >
        <Scale size={15} />
        <span>Tata Kelola</span>
      </Link>
      <details class="nav-more">
        <summary class="btn btn-quiet btn-compact {secondaryActive ? 'is-active' : ''}">
          <span>Lainnya</span>
          <ChevronDown size={14} />
        </summary>
        <div class="nav-more-menu" role="menu">
          <Link
            href={withRoleHref("/timeline", effectiveRole)}
            class="btn btn-quiet btn-compact {activePath === '/timeline' ? 'is-active' : ''}"
          >
            <GanttChartSquare size={15} />
            <span>Timeline &amp; Jadwal</span>
          </Link>
          <Link
            href={withRoleHref("/peta-jalan", effectiveRole)}
            class="btn btn-quiet btn-compact {activePath === '/peta-jalan' ? 'is-active' : ''}"
          >
            <ListChecks size={15} />
            <span>Peta Jalan</span>
          </Link>
          <Link
            href="/api-docs"
            class="btn btn-quiet btn-compact {activePath === '/api-docs' ? 'is-active' : ''}"
          >
            <KeyRound size={15} />
            <span>API &amp; Kunci</span>
          </Link>
          <Link
            href="/arsitektur"
            class="btn btn-quiet btn-compact {activePath === '/arsitektur' ? 'is-active' : ''}"
          >
            <Layers size={15} />
            <span>Arsitektur</span>
          </Link>
        </div>
      </details>
      <button type="button" class="btn btn-quiet btn-compact" onclick={onToggleTheme} aria-label="Ganti Tema">
        {#if theme === "dark"}
          <Sun size={15} />
        {:else}
          <Moon size={15} />
        {/if}
      </button>
    </nav>
  </div>
</header>

<ScopeRibbon {activePath} {wide} />

{@render children()}

<SiteFooter />
