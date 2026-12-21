<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import ArrowDownRight from "lucide-svelte/icons/arrow-down-right";
  import BarChart3 from "lucide-svelte/icons/bar-chart-3";
  import Compass from "lucide-svelte/icons/compass";
  import Scale from "lucide-svelte/icons/scale";
  import AppShell from "@/components/layout/AppShell.svelte";
  import ViewModeToggle from "@/components/ui/ViewModeToggle.svelte";
  import PolicyPrescriptionCard from "@/components/policy/PolicyPrescriptionCard.svelte";
  import PolicyPlainGlossary from "@/components/policy/PolicyPlainGlossary.svelte";
  import type { PolicyBriefReport } from "@/lib/policy-types";

  interface Props {
    brief: PolicyBriefReport;
  }

  let { brief }: Props = $props();
  let selectedRole = $state("semua");

  const activeRoleMeta = $derived(
    brief.decision_roles.find((r) => r.id === selectedRole) ?? brief.decision_roles[0]
  );

  const visiblePolicies = $derived(
    selectedRole === "semua"
      ? brief.prescriptions
      : brief.prescriptions.filter((p) => p.role_groups.includes(selectedRole))
  );

  function jumpToPolicy(policyId: string) {
    selectedRole = "semua";
    const el = document.getElementById(policyId.toLowerCase());
    el?.scrollIntoView({ behavior: "smooth", block: "start" });
  }
</script>

<AppShell
  title="Aksi & Kebijakan Kesejahteraan · Sistem Insight Nasional"
  activePath="/kebijakan"
  wide={true}
>
  <main class="container" style="max-width: 1180px">
    <section class="calm-hero" style="margin-bottom: 1rem">
      <div class="calm-item-head">
        <div>
          <span class="kicker">{brief.executive_bluf.kicker} · {brief.ref_area_name}</span>
          <h1 style="margin: 0.25rem 0 0.45rem; font-size: 1.72rem; font-family: var(--font-serif)">
            {brief.executive_bluf.headline}
          </h1>
          <p style="margin: 0; max-width: 76ch; line-height: 1.56; color: var(--ink-primary)">
            {brief.executive_bluf.summary}
          </p>
        </div>
        <div style="display: flex; flex-direction: column; gap: 0.5rem; align-items: flex-start; min-width: 0; max-width: 100%">
          <ViewModeToggle
            readLabel="Gulir Halaman"
            paparanLabel="Mode Paparan (9 Slide)"
            activeMode="read"
            paparanHref="/kebijakan/paparan"
          />
          <Link href="/kesejahteraan?tampilan=grafik" class="btn btn-quiet btn-compact">
            <BarChart3 size={14} />
            <span>Lihat 26 Grafik Bukti</span>
          </Link>
        </div>
      </div>

      <div class="welfare-verdict-rule" style="margin-top: 0.85rem">
        <strong>{brief.executive_bluf.core_paradox}</strong>
        <div style="margin-top: 0.25rem; font-size: 0.82rem; color: var(--ink-muted)">
          {brief.executive_bluf.framework_note}
        </div>
      </div>
    </section>

    <section aria-label="Empat Kenyataan Warga Tanpa Jargon">
      <div style="display: flex; justify-content: space-between; align-items: baseline; flex-wrap: wrap; gap: 0.5rem">
        <h2 style="margin: 0; font-size: 1.08rem">Empat Kenyataan di Lapangan (Bahasa Warga)</h2>
        <span style="font-size: 0.8rem; color: var(--ink-muted)">
          Klik kartu untuk langsung melompat ke resep kebijakannya
        </span>
      </div>
      <div class="policy-signal-grid">
        {#each brief.headline_signals as sig (sig.id)}
          <article class="policy-signal-card">
            <div class="policy-signal-figure">{sig.figure}</div>
            <h3 style="margin: 0; font-size: 0.98rem; line-height: 1.38">{sig.plain_headline}</h3>
            <p style="margin: 0; font-size: 0.82rem; color: var(--ink-secondary); line-height: 1.45">
              {sig.technical_basis}
            </p>
            <div style="margin-top: auto; padding-top: 0.35rem">
              <button
                type="button"
                class="policy-chip-link"
                onclick={() => jumpToPolicy(sig.linked_policy_id)}
              >
                <span>Lihat Aksi {sig.linked_policy_id}</span>
                <ArrowDownRight size={13} />
              </button>
            </div>
            <footer class="data-source-footer" style="margin-top: 0.25rem">
              <strong>Sumber:</strong> {sig.source_citation}
            </footer>
          </article>
        {/each}
      </div>
    </section>

    <section class="policy-role-panel" aria-label="Filter Kewenangan Pengambil Keputusan">
      <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.5rem; flex-wrap: wrap">
        <Compass size={16} style="color: var(--brand-teal)" aria-hidden="true" />
        <strong style="font-size: 0.94rem">Pilih Peran Kewenangan Anda agar Fokus pada 1–3 Aksi Nyata:</strong>
        <span class="mono" style="font-size: 0.78rem; color: var(--status-ok); font-weight: 700">
          {visiblePolicies.length} dari {brief.prescriptions.length} resep ditampilkan
        </span>
      </div>
      <div class="calm-tabs" role="tablist" aria-label="Saring resep berdasarkan peran OPD">
        {#each brief.decision_roles as role (role.id)}
          <button
            type="button"
            class="calm-tab"
            class:is-active={selectedRole === role.id}
            onclick={() => (selectedRole = role.id)}
          >
            <span>{role.label}</span>
          </button>
        {/each}
      </div>
      {#if activeRoleMeta}
        <p style="margin: 0.55rem 0 0; font-size: 0.84rem; color: var(--ink-muted)">
          <strong>Fokus peran:</strong> {activeRoleMeta.focus}
        </p>
      {/if}
    </section>

    <section class="policy-card-stack" aria-label="Daftar Resep Kebijakan Kesejahteraan">
      {#each visiblePolicies as policy (policy.id)}
        <PolicyPrescriptionCard {policy} />
      {/each}
    </section>

    <section class="welfare-verdict" aria-label="Realitas Ruang Fiskal APBD 2026">
      <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.35rem">
        <Scale size={16} style="color: var(--accent-clay)" />
        <strong>Batas Realitas Anggaran APBD 2026 &amp; Disiplin Prioritas</strong>
      </div>
      <p style="margin: 0; font-size: 0.9rem; line-height: 1.54; color: var(--ink-primary)">
        {brief.fiscal_reality_note}
      </p>
      <footer class="data-source-footer" style="margin-top: 0.6rem">
        <strong>Sumber:</strong> DJPK SIKD Kemenkeu (APBD Mempawah 2020–2026), BPS Prov. Kalbar (APBDesa 2022–2025), &amp; Kontrak Pengukuran Dampak Portal
      </footer>
    </section>

    <PolicyPlainGlossary items={brief.plain_glossary} />
  </main>
</AppShell>
