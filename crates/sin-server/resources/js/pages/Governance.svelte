<script lang="ts">
  import { onMount } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import Layers from "lucide-svelte/icons/layers";
  import Scale from "lucide-svelte/icons/scale";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import ViewModeToggle from "@/components/ui/ViewModeToggle.svelte";
  import GovernanceKpiAndGates from "@/components/governance/GovernanceKpiAndGates.svelte";
  import GovernanceOscalTable from "@/components/governance/GovernanceOscalTable.svelte";
  import GovernancePresenter from "@/components/governance/GovernancePresenter.svelte";
  import GovernanceProcessWorkflows from "@/components/governance/GovernanceProcessWorkflows.svelte";
  import { withViewTransition } from "@/lib/presentation-motion";
  import type { EpssGovernanceReport } from "@/lib/governance-types";

  interface Props {
    report: EpssGovernanceReport;
  }

  let { report }: Props = $props();
  let mode = $state<"page" | "paparan">("page");
  let currentSlide = $state(0);
  let audienceOnly = $state(false);

  function syncUrl(nextMode: "page" | "paparan", slideIdx = currentSlide) {
    if (typeof window === "undefined") return;
    const url = new URL(window.location.href);
    if (nextMode === "paparan") {
      url.searchParams.set("mode", "paparan");
      url.hash = `#slide-${slideIdx + 1}`;
    } else {
      url.searchParams.delete("mode");
      url.searchParams.delete("audiens");
      url.hash = "";
    }
    window.history.replaceState(window.history.state, "", url.pathname + url.search + url.hash);
  }

  function enterPresentation() {
    withViewTransition(() => {
      mode = "paparan";
      syncUrl("paparan", currentSlide);
    });
  }

  function exitPresentation() {
    withViewTransition(() => {
      mode = "page";
      syncUrl("page");
    });
  }

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    if (params.get("audiens") === "1") audienceOnly = true;
    if (params.get("mode") === "paparan" || params.get("mode") === "deck") {
      mode = "paparan";
      const m = window.location.hash.match(/^#slide-(\d+)$/);
      if (m) {
        const parsed = Number.parseInt(m[1], 10) - 1;
        if (parsed >= 0 && parsed < 6) currentSlide = parsed;
      }
    }
  });
</script>

<svelte:head>
  <title>
    {mode === "paparan"
      ? "Paparan · Tata Kelola EPSS × UU 28/2026 · Sistem Insight Nasional"
      : "Tata Kelola EPSS × UU 28/2026 × Gerbang Anggaran · Sistem Insight Nasional"}
  </title>
</svelte:head>

{#if mode === "paparan"}
  <GovernancePresenter
    {report}
    current={currentSlide}
    {audienceOnly}
    onChangeIndex={(idx) => {
      currentSlide = idx;
      syncUrl("paparan", idx);
    }}
    onExit={exitPresentation}
  />
{:else}
  <AppShell
    title="Tata Kelola EPSS × UU 28/2026 · Sistem Insight Nasional"
    activePath="/tata-kelola"
    wide={true}
  >
    <main class="container" style="max-width: 1240px">
      <section class="calm-hero" style="margin-bottom: 1rem">
        <div class="calm-item-head">
          <div>
            <span class="kicker">Governance-as-Code · Bahan Diskusi &amp; Penyelarasan Bersama</span>
            <h1 style="margin: 0.25rem 0 0.4rem; font-size: 1.68rem">
              Aturan Main Resmi: EPSS ({report.official_letter}) × UU No. 28/2026 SDI × Gerbang Anggaran
            </h1>
            <p style="margin: 0; max-width: 78ch; color: var(--ink-muted)">
              Pemetaan deterministik berpola <strong>FINOS CALM</strong> + <strong>NIST OSCAL {report.oscal_version}</strong>
              untuk menyelaraskan kerja sama Walidata (Diskominfo), Koordinator Forum SDI (Bapperida),
              Pembina Data (BPS), Sekda/TAPD, Inspektorat, dan 23 OPD tanpa menambah beban rapat atau aplikasi baru.
            </p>
          </div>
          <div style="display: flex; flex-direction: column; gap: 0.5rem; align-items: flex-start; min-width: 0; max-width: 100%">
            <ViewModeToggle
              readLabel="Gulir Halaman"
              slideCount={6}
              activeMode="read"
              onEnterPaparan={enterPresentation}
            />
            <Link href="/arsitektur?model=to-be-l2-04" class="btn btn-quiet btn-compact">
              <Layers size={14} />
              <span>Lihat Diagram CALM L2-04</span>
            </Link>
          </div>
        </div>

        <div class="editorial-meta-line" style="margin-top: 0.75rem">
          <Badge tone="ok">IPS 2026: {report.baseline_ips_2026.toFixed(2).replace(".", ",")} ({report.baseline_predicate_2026})</Badge>
          <span class="mono">NIST OSCAL {report.oscal_version}</span>
          <span aria-hidden="true">·</span>
          <span>{report.total_controls} Kontrol · 23 OPD</span>
          <span aria-hidden="true">·</span>
          <a href="/api/v1/governance" class="calm-code-chip" style="text-decoration: none">
            <Scale size={12} aria-hidden="true" /> JSON API /api/v1/governance
          </a>
        </div>
      </section>

      <GovernanceKpiAndGates {report} />
      <GovernanceProcessWorkflows {report} />
      <GovernanceOscalTable {report} />
    </main>
  </AppShell>
{/if}
