<script lang="ts">
  import Home from "lucide-svelte/icons/home";
  import MapPin from "lucide-svelte/icons/map-pin";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Users from "lucide-svelte/icons/users";
  import Badge from "@/components/ui/Badge.svelte";
  import DataTableFigure from "@/components/ui/DataTableFigure.svelte";
  import type { DtsenMempawahLive } from "@/lib/welfare-types";

  interface Props {
    dtsen: DtsenMempawahLive;
  }

  let { dtsen }: Props = $props();

  const fmtInt = (n: number): string => n.toLocaleString("id-ID");
  const topHighlights = $derived(dtsen.vulnerability_highlights.slice(0, 8));
  const kalbarSharePct = $derived(
    dtsen.total_keluarga_kalbar && dtsen.total_keluarga_kalbar > 0
      ? ((dtsen.total_keluarga_mempawah / dtsen.total_keluarga_kalbar) * 100)
          .toFixed(1)
          .replace(".", ",")
      : null
  );
</script>

<section class="dtsen-section" aria-label="Peta Keluarga Desil 1 DTSEN Mempawah">
  <div class="dtsen-head">
    <div>
      <span class="kicker">PostgreSQL Live · Kemenko Pemberdayaan Masyarakat · Auto-Sync Sensor Versi</span>
      <h2 style="margin: 0.2rem 0 0.25rem; font-size: 1.22rem">
        Peta Keluarga Desil 1 (DTSEN) di {dtsen.villages_covered} Desa/Kelurahan Mempawah
      </h2>
      <p style="margin: 0; font-size: 0.87rem; color: var(--ink-muted)">
        Seluruh angka agregat publik (nol data pribadi/NIK) ditarik otomatis dari Dashboard DTSEN Versi {dtsen.versi_data} (pembaruan {dtsen.updated_date}) untuk menajamkan sasaran bantuan sosial, air minum, rumah layak huni, dan pemberdayaan ekonomi.
      </p>
    </div>
    <div class="dtsen-badges">
      <Badge tone="ok"><Users size={12} /> <span>{fmtInt(dtsen.total_keluarga_mempawah)} KK · {fmtInt(dtsen.total_penduduk_mempawah)} Jiwa</span></Badge>
      <Badge tone="neutral"><MapPin size={12} /> <span>{dtsen.villages_covered} Desa/Kel</span></Badge>
      <Badge tone="warn"><span>Pembaruan {dtsen.updated_date}</span></Badge>
    </div>
  </div>

  <div class="dtsen-kpi-row">
    <article class="card dtsen-kpi">
      <span class="dtsen-kpi-lbl">Total Keluarga Desil 1</span>
      <strong class="dtsen-kpi-val">{fmtInt(dtsen.total_keluarga_mempawah)} KK</strong>
      <span class="dtsen-kpi-sub">
        {fmtInt(dtsen.total_penduduk_mempawah)} penduduk
        {#if kalbarSharePct}· {kalbarSharePct}% dari Kalbar ({fmtInt(dtsen.total_keluarga_kalbar ?? 0)} KK){/if}
      </span>
    </article>
    <article class="card dtsen-kpi">
      <span class="dtsen-kpi-lbl">Lansia &amp; Disabilitas Desil 1</span>
      <strong class="dtsen-kpi-val">{fmtInt(dtsen.total_lansia_mempawah)} Lansia</strong>
      <span class="dtsen-kpi-sub">{fmtInt(dtsen.total_disabilitas_mempawah)} penyandang disabilitas</span>
    </article>
    {#if dtsen.total_keluarga_nasional}
      <article class="card dtsen-kpi">
        <span class="dtsen-kpi-lbl">Konteks Nasional Desil 1</span>
        <strong class="dtsen-kpi-val">{fmtInt(dtsen.total_keluarga_nasional)} KK</strong>
        <span class="dtsen-kpi-sub">Acuan DTSEN versi {dtsen.versi_data} ({dtsen.period})</span>
      </article>
    {/if}
  </div>

  {#if topHighlights.length > 0}
    <div class="dtsen-subhead"><ShieldAlert size={15} /> <span>Celah Layanan &amp; Kerentanan Terbesar Desil 1 Mempawah</span></div>
    <div class="dtsen-grid">
      {#each topHighlights as item (item.id)}
        <article class="card dtsen-card">
          <div class="dtsen-card-top">
            <span class="dtsen-cat">{item.category}</span>
            {#if item.share_pct !== null}
              <Badge tone={item.share_pct >= 40 ? "warn" : "neutral"}>
                {item.share_pct.toFixed(1).replace(".", ",")}%
              </Badge>
            {/if}
          </div>
          <strong class="dtsen-card-val">{fmtInt(item.value)} {item.unit}</strong>
          <p class="dtsen-card-lbl">{item.label}</p>
        </article>
      {/each}
    </div>
    <p class="dtsen-src">
      Sumber: Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (versi {dtsen.versi_data}, diperbarui {dtsen.updated_date}) · PostgreSQL Live
    </p>
  {/if}

  <div class="welfare-split" style="margin-top: 1rem">
    {#if dtsen.kecamatan_rows.length > 0}
      <DataTableFigure
        title="Sebaran Desil 1 per Kecamatan (9 Kecamatan)"
        subtitle="Urutan jumlah keluarga Desil 1 beserta celah program bantuan, rumah kurang layak huni (RTLH), dan keluarga tanpa air minum layak."
        scope="9 Kecamatan · Mempawah"
        caption="Sebaran keluarga, penduduk, belum terima program, RTLH, dan tanpa air minum layak Desil 1 per kecamatan di Kabupaten Mempawah"
        source={`Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Versi ${dtsen.versi_data}, ${dtsen.updated_date})`}
      >
        {#snippet icon()}
          <MapPin size={17} />
        {/snippet}
        <thead>
          <tr>
            <th scope="col">Kecamatan</th>
            <th scope="col">Keluarga</th>
            <th scope="col">Penduduk</th>
            <th scope="col">0 Program</th>
            <th scope="col">RTLH</th>
            <th scope="col">Air Minum</th>
          </tr>
        </thead>
        <tbody>
          {#each dtsen.kecamatan_rows as row (row.bps_code)}
            <tr>
              <td><strong>{row.kecamatan}</strong></td>
              <td class="mono">{fmtInt(row.keluarga)}</td>
              <td class="mono">{fmtInt(row.penduduk)}</td>
              <td class="mono">{fmtInt(row.belum_program)}</td>
              <td class="mono">{fmtInt(row.rtlh)}</td>
              <td class="mono">{fmtInt(row.tanpa_air_minum)}</td>
            </tr>
          {/each}
        </tbody>
      </DataTableFigure>
    {/if}

    {#if dtsen.priority_villages.length > 0}
      <DataTableFigure
        title="Daftar Desa/Kelurahan Prioritas Penanganan"
        subtitle="Desa/kelurahan dengan peringkat prioritas tertinggi dan konsentrasi keluarga Desil 1 terbesar di Kabupaten Mempawah."
        scope={`Top ${dtsen.priority_villages.length} dari ${dtsen.villages_covered} Desa/Kel`}
        caption="Desa dan kelurahan prioritas penanganan kemiskinan Desil 1 menurut Dashboard DTSEN Kemenko PM"
        source={`Kemenko Pemberdayaan Masyarakat — Dashboard DTSEN Desil 1 (Versi ${dtsen.versi_data}, ${dtsen.updated_date})`}
      >
        {#snippet icon()}
          <Home size={17} />
        {/snippet}
        <thead>
          <tr>
            <th scope="col">Desa / Kelurahan</th>
            <th scope="col">Kecamatan</th>
            <th scope="col">Prioritas</th>
            <th scope="col">Keluarga</th>
            <th scope="col">0 Program</th>
            <th scope="col">RTLH</th>
          </tr>
        </thead>
        <tbody>
          {#each dtsen.priority_villages as v (v.bps_code)}
            <tr>
              <td><strong>{v.desa}</strong></td>
              <td>{v.kecamatan}</td>
              <td>
                <Badge tone={v.prioritas.includes("1") || v.prioritas.includes("2") ? "warn" : "neutral"}>
                  {v.prioritas}
                </Badge>
              </td>
              <td class="mono">{fmtInt(v.keluarga)}</td>
              <td class="mono">{fmtInt(v.belum_program)}</td>
              <td class="mono">{fmtInt(v.rtlh)}</td>
            </tr>
          {/each}
        </tbody>
      </DataTableFigure>
    {/if}
  </div>
</section>

<style>
  .dtsen-section { margin: 1.35rem 0 1.25rem; }
  .dtsen-head {
    display: flex; justify-content: space-between; align-items: flex-start;
    gap: 0.85rem; flex-wrap: wrap; margin-bottom: 0.85rem;
  }
  .dtsen-badges { display: flex; gap: 0.45rem; flex-wrap: wrap; }
  .dtsen-kpi-row {
    display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 0.75rem; margin-bottom: 0.9rem;
  }
  .dtsen-kpi { padding: 0.85rem 1rem; display: flex; flex-direction: column; gap: 0.2rem; }
  .dtsen-kpi-lbl { font-size: 0.76rem; font-weight: 700; color: var(--ink-muted); }
  .dtsen-kpi-val { font-size: 1.28rem; color: var(--ink); }
  .dtsen-kpi-sub { font-size: 0.8rem; color: var(--ink-secondary); }
  .dtsen-subhead {
    display: flex; align-items: center; gap: 0.45rem;
    font-size: 0.92rem; font-weight: 700; color: var(--ink); margin: 0.75rem 0 0.55rem;
  }
  .dtsen-grid {
    display: grid; grid-template-columns: repeat(auto-fit, minmax(225px, 1fr));
    gap: 0.7rem;
  }
  .dtsen-card { padding: 0.8rem 0.9rem; display: flex; flex-direction: column; gap: 0.25rem; }
  .dtsen-card-top { display: flex; justify-content: space-between; align-items: center; gap: 0.4rem; }
  .dtsen-cat { font-size: 0.72rem; font-weight: 700; color: var(--ink-muted); text-transform: uppercase; letter-spacing: 0.03em; }
  .dtsen-card-val { font-size: 1.08rem; color: var(--ink); }
  .dtsen-card-lbl { margin: 0; font-size: 0.82rem; line-height: 1.38; color: var(--ink-secondary); }
  .dtsen-src { margin: 0.55rem 0 0; font-size: 0.74rem; color: var(--ink-muted); }
  .mono { font-family: var(--font-mono); }
</style>
