<script lang="ts">
  import type { Snippet } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import Sun from "lucide-svelte/icons/sun";
  import Moon from "lucide-svelte/icons/moon";
  import GanttChartSquare from "lucide-svelte/icons/gantt-chart-square";
  import ListChecks from "lucide-svelte/icons/list-checks";
  import Layers from "lucide-svelte/icons/layers";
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
    ["/timeline", "/peta-jalan", "/api-docs", "/arsitektur", "/akun", "/masuk", "/daftar", "/admin/akses"].includes(activePath)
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
      <Link href="/" class="nav-link {activePath === '/' ? 'is-active' : ''}">
        Beranda
      </Link>
      <Link
        href="/kesejahteraan"
        class="nav-link {activePath === '/kesejahteraan' ? 'is-active' : ''}"
      >
        Kesejahteraan &amp; DTSEN
      </Link>
      <Link
        href="/kualitas-pertumbuhan"
        class="nav-link {activePath === '/kualitas-pertumbuhan' ? 'is-active' : ''}"
      >
        Kualitas Pertumbuhan
      </Link>
      <Link
        href="/kebijakan"
        class="nav-link {activePath === '/kebijakan' ? 'is-active' : ''}"
      >
        Kebijakan
      </Link>
      <Link
        href="/tata-kelola"
        class="nav-link {activePath === '/tata-kelola' ? 'is-active' : ''}"
      >
        Tata Kelola
      </Link>
      <details class="nav-more">
        <summary class="nav-link {secondaryActive ? 'is-active' : ''}" style="gap: 0.28rem">
          <span>Lainnya</span>
          <ChevronDown size={14} aria-hidden="true" />
        </summary>
        <div class="nav-more-menu" role="menu">
          <Link
            href={withRoleHref("/timeline", effectiveRole)}
            class="btn btn-quiet btn-compact {activePath === '/timeline' ? 'is-active' : ''}"
          >
            <GanttChartSquare size={15} aria-hidden="true" />
            <span>Timeline &amp; Jadwal</span>
          </Link>
          <Link
            href={withRoleHref("/peta-jalan", effectiveRole)}
            class="btn btn-quiet btn-compact {activePath === '/peta-jalan' ? 'is-active' : ''}"
          >
            <ListChecks size={15} aria-hidden="true" />
            <span>Peta Jalan</span>
          </Link>
          <Link
            href="/api-docs"
            class="btn btn-quiet btn-compact {activePath === '/api-docs' ? 'is-active' : ''}"
          >
            <KeyRound size={15} aria-hidden="true" />
            <span>API &amp; Kunci</span>
          </Link>
          <Link
            href="/akun"
            class="btn btn-quiet btn-compact {['/akun', '/masuk', '/daftar'].includes(activePath) ? 'is-active' : ''}"
          >
            <KeyRound size={15} aria-hidden="true" />
            <span>Akun Pengembang</span>
          </Link>
          <Link
            href="/admin/akses"
            class="btn btn-quiet btn-compact {activePath === '/admin/akses' ? 'is-active' : ''}"
          >
            <Layers size={15} aria-hidden="true" />
            <span>Admin Akses</span>
          </Link>
          <Link
            href="/arsitektur"
            class="btn btn-quiet btn-compact {activePath === '/arsitektur' ? 'is-active' : ''}"
          >
            <Layers size={15} aria-hidden="true" />
            <span>Arsitektur</span>
          </Link>
        </div>
      </details>
      <button
        type="button"
        class="btn btn-quiet btn-compact"
        style="min-width: 44px; padding-inline: 0.65rem"
        onclick={onToggleTheme}
        aria-label="Ganti Tema"
      >
        {#if theme === "dark"}
          <Sun size={15} aria-hidden="true" />
        {:else}
          <Moon size={15} aria-hidden="true" />
        {/if}
      </button>
    </nav>
  </div>
</header>

<ScopeRibbon {activePath} {wide} />

{@render children()}

<SiteFooter />
