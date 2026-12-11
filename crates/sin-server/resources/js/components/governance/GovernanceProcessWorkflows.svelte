<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import CalendarClock from "lucide-svelte/icons/calendar-clock";
  import GitBranch from "lucide-svelte/icons/git-branch";
  import Badge from "@/components/ui/Badge.svelte";
  import type { EpssGovernanceReport } from "@/lib/governance-types";

  interface Props {
    report: EpssGovernanceReport;
    compact?: boolean;
  }

  let { report, compact = false }: Props = $props();
  let selectedId = $state<string>("ALL");

  const workflows = $derived(report.business_processes ?? []);
  const visibleWorkflows = $derived(
    selectedId === "ALL" ? workflows : workflows.filter((w) => w.id === selectedId),
  );
</script>

<section class="growth-section" id="proses-bisnis">
  {#if !compact}
    <div style="display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: 0.75rem">
      <div>
        <h2 style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.25rem">
          <GitBranch size={18} />
          Peta Proses Bisnis Hulu–Hilir (Business Process as Code · BP-01–BP-05)
        </h2>
        <p class="section-sub" style="margin: 0">
          Menghubungkan data hulu, titik keputusan resmi pemangku kepentingan, dan celah konteks lapangan dari aturan baku agar insight terikat ke tuas tindakan nyata.
        </p>
      </div>
      <div style="display: flex; flex-wrap: wrap; gap: 0.35rem" role="tablist" aria-label="Filter proses bisnis">
        <button
          type="button"
          class={`calm-code-chip ${selectedId === "ALL" ? "active" : ""}`}
          style={selectedId === "ALL" ? "background: var(--brand-600); color: #fff; border-color: var(--brand-600)" : ""}
          onclick={() => (selectedId = "ALL")}
        >
          Semua ({workflows.length})
        </button>
        {#each workflows as wf (wf.id)}
          <button
            type="button"
            class={`calm-code-chip ${selectedId === wf.id ? "active" : ""}`}
            style={selectedId === wf.id ? "background: var(--brand-600); color: #fff; border-color: var(--brand-600)" : ""}
            onclick={() => (selectedId = wf.id)}
          >
            {wf.id}
          </button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="growth-kpi-grid" style="margin-top: 0.9rem">
    {#each visibleWorkflows as wf (wf.id)}
      <article class="growth-kpi-card" style="display: flex; flex-direction: column; gap: 0.55rem">
        <div style="display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0.4rem">
          <div style="display: flex; align-items: center; gap: 0.4rem; flex-wrap: wrap">
            <code>{wf.id}</code>
            <Badge tone="brand">{wf.category}</Badge>
          </div>
          <span style="display: inline-flex; align-items: center; gap: 0.25rem; font-size: 0.74rem; color: var(--ink-muted)">
            <CalendarClock size={12} /> {wf.cycle}
          </span>
        </div>

        <h3 style="margin: 0; font-size: 1rem; line-height: 1.35">{wf.title}</h3>

        {#if !compact}
          <div style="font-size: 0.78rem; color: var(--ink-secondary)">
            <strong>Input Hulu:</strong>
            <ul style="margin: 0.2rem 0 0; padding-left: 1.1rem">
              {#each wf.upstream_inputs as inp}
                <li>{inp}</li>
              {/each}
            </ul>
          </div>
        {/if}

        <div style="display: flex; flex-direction: column; gap: 0.45rem">
          <div style="font-size: 0.78rem; font-weight: 600; color: var(--ink-primary)">
            Titik Keputusan ({wf.decision_points.length}):
          </div>
          {#each wf.decision_points as dp (dp.id)}
            <div style="padding: 0.45rem 0.6rem; border-left: 3px solid var(--brand-600); background: var(--surface-subtle, rgba(15,23,42,0.03)); border-radius: 0.35rem; font-size: 0.77rem">
              <div style="display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0.25rem">
                <strong>{dp.id} · {dp.title}</strong>
                <span style="color: var(--ink-muted)">{dp.window}</span>
              </div>
              <div style="color: var(--ink-secondary); margin-top: 0.15rem">
                <strong>Pengampu:</strong> <code>{dp.decision_owner_entity_id}</code> · <strong>Forum:</strong> {dp.forum}
              </div>
              {#if !compact && dp.actionable_levers.length > 0}
                <div style="color: var(--ink-secondary); margin-top: 0.2rem">
                  <ArrowRight size={11} style="display: inline; vertical-align: middle" /> {dp.actionable_levers[0]}
                </div>
              {/if}
            </div>
          {/each}
        </div>

        <div style="padding: 0.45rem 0.6rem; border: 1px solid var(--border); border-radius: 0.35rem; font-size: 0.75rem; color: var(--ink-secondary)">
          <div style="display: flex; align-items: center; gap: 0.3rem; font-weight: 600; color: var(--warn-fg, #9a6700); margin-bottom: 0.2rem">
            <AlertTriangle size={13} /> Celah Konteks Terbuka ({wf.known_context_gaps.length})
          </div>
          <ul style="margin: 0; padding-left: 1.05rem">
            {#each (compact ? wf.known_context_gaps.slice(0, 1) : wf.known_context_gaps) as gap}
              <li>{gap}</li>
            {/each}
          </ul>
        </div>

        <div style="display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center; margin-top: auto; padding-top: 0.25rem; font-size: 0.74rem">
          {#each wf.linked_epss_codes as code}
            <Badge tone="warn">EPSS {code}</Badge>
          {/each}
          {#each wf.linked_routes as route}
            <Link href={route} class="calm-code-chip" style="text-decoration: none">{route}</Link>
          {/each}
        </div>
      </article>
    {/each}
  </div>
</section>
