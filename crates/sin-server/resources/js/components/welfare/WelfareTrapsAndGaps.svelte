<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Compass from "lucide-svelte/icons/compass";
  import ArrowUpRight from "lucide-svelte/icons/arrow-up-right";
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import type { WelfareMethodTrap, WelfareRoadmapGap } from "@/lib/welfare-types";

  interface Props {
    traps: WelfareMethodTrap[];
    gaps: WelfareRoadmapGap[];
  }

  let { traps, gaps }: Props = $props();
</script>

<section class="welfare-panel" style="margin-top: 1.25rem" aria-label="Tiga Jebakan Teknis Metodologi">
  <div style="display: flex; align-items: center; gap: 0.45rem; margin-bottom: 0.35rem">
    <ShieldAlert size={18} />
    <h2 style="margin: 0; font-size: 1.08rem">Tiga Jebakan Teknis Pembacaan Data Mikro</h2>
  </div>
  <p style="margin: 0; font-size: 0.84rem; color: var(--ink-muted)">
    Disiplin metodologis wajib agar indikator kesejahteraan tidak disalahbaca dalam rapat evaluasi RPJMD maupun pembahasan DPRD.
  </p>

  <div class="welfare-trap-grid">
    {#each traps as trap (trap.id)}
      <article class="welfare-trap-card">
        <strong style="display: block; margin-bottom: 0.35rem">{trap.title}</strong>
        <p style="margin: 0 0 0.45rem; color: var(--ink-primary)">{trap.rule}</p>
        <p style="margin: 0; font-size: 0.79rem; color: var(--ink-secondary)">
          <strong>Penerapan di portal:</strong> {trap.example}
        </p>
      </article>
    {/each}
  </div>
</section>

<div style="margin-top: 1rem">
  <DataTableFigure
    title="Celah Indikator yang Belum Tersedia (Masuk Peta Jalan)"
    subtitle="Portal tidak mengarang angka untuk indikator yang belum diterbitkan instansi sumber. Setiap celah di bawah ini dijadwalkan dalam rencana integrasi resmi."
    caption="Daftar celah indikator kesejahteraan mikro beserta status ketersediaan dan rencana sumber pengisian"
    source="Audit Ketersediaan Database PostgreSQL, Katalog WebAPI BPS 6104/6100, Kemendesa PDTT, SP2KP Kemendag, & Peta Jalan Sistem Insight Nasional"
  >
    {#snippet icon()}
      <Compass size={18} />
    {/snippet}
    {#snippet headerAction()}
      <Link href="/peta-jalan" class="btn btn-quiet btn-compact">
        <span>Buka Peta Jalan Lengkap</span>
        <ArrowUpRight size={14} />
      </Link>
    {/snippet}
    <thead>
      <tr>
        <th scope="col">Meteran</th>
        <th scope="col">Indikator / Kebutuhan Data</th>
        <th scope="col">Status Saat Ini</th>
        <th scope="col">Target Jadwal</th>
        <th scope="col">Jalur Pengisian</th>
      </tr>
    </thead>
    <tbody>
      {#each gaps as gap (gap.id)}
        <tr>
          <td><Badge tone="neutral">{gap.meter_label}</Badge></td>
          <td><strong>{gap.indicator_title}</strong></td>
          <td><Badge tone="warn">{gap.status_label}</Badge></td>
          <td style="white-space: nowrap">{gap.target_window}</td>
          <td style="color: var(--ink-secondary)">{gap.source_plan}</td>
        </tr>
      {/each}
    </tbody>
  </DataTableFigure>
</div>
