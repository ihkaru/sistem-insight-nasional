<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Compass from "lucide-svelte/icons/compass";
  import ArrowUpRight from "lucide-svelte/icons/arrow-up-right";
  import Badge from "@/components/ui/Badge.svelte";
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

<section class="welfare-panel" style="margin-top: 1rem" aria-label="Daftar Celah Data dan Peta Jalan">
  <div style="display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap">
    <div style="display: flex; align-items: center; gap: 0.45rem">
      <Compass size={18} />
      <h2 style="margin: 0; font-size: 1.08rem">Celah Indikator yang Belum Tersedia (Masuk Peta Jalan)</h2>
    </div>
    <Link href="/peta-jalan" class="btn btn-quiet btn-compact">
      <span>Buka Peta Jalan Lengkap</span>
      <ArrowUpRight size={14} />
    </Link>
  </div>
  <p style="margin: 0.35rem 0 0.65rem; font-size: 0.83rem; color: var(--ink-muted)">
    Portal tidak mengarang angka untuk indikator yang belum dirilis di hulu. Setiap celah di bawah ini dijadwalkan dalam rencana integrasi resmi.
  </p>

  <table class="welfare-table">
    <thead>
      <tr>
        <th>Meteran</th>
        <th>Indikator / Kebutuhan Data</th>
        <th>Status Saat Ini</th>
        <th>Target Jadwal</th>
        <th>Jalur Pengisian</th>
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
  </table>
</section>
