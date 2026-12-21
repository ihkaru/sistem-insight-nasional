<script lang="ts">
  import WelfareLineChart from "@/components/welfare/WelfareLineChart.svelte";
  import type { ExternalSignalsHistory } from "@/lib/growth-live-types";

  interface Props {
    history: ExternalSignalsHistory;
  }

  let { history }: Props = $props();

  let sectionFilter = $state<"semua" | "moneter" | "komoditas" | "iklim" | "asean">("semua");
  let monMetric = $state<"birate" | "reer">("birate");
  let commGroupA = $state<"cpo_alum" | "rubber">("cpo_alum");
  let commGroupB = $state<"rice_urea" | "brent">("rice_urea");
  let aseanMetric = $state<"gdp" | "ppp" | "inf" | "unemp">("gdp");

  const show = (g: "moneter" | "komoditas" | "iklim" | "asean") =>
    sectionFilter === "semua" || sectionFilter === g;

  const aseanPalette: Record<string, string> = {
    IDN: "var(--accent-clay)",
    MYS: "var(--brand-teal)",
    THA: "#2563eb",
    VNM: "#15803d",
    PHL: "#7c3aed",
  };

  const activeAseanSeries = $derived.by(() => {
    const rows =
      aseanMetric === "gdp"
        ? history.asean.gdp_growth
        : aseanMetric === "ppp"
          ? history.asean.gdp_per_capita_ppp
          : aseanMetric === "inf"
            ? history.asean.inflation_cpi
            : history.asean.unemployment;
    return rows.map((r) => ({
      name: r.country_name,
      color: aseanPalette[r.country_iso3] ?? "var(--ink-muted)",
      dashed: !r.highlight,
      values: r.values,
    }));
  });

  const aseanMeta = $derived.by(() => {
    if (aseanMetric === "ppp") {
      return {
        title: "PDB per Kapita PPP ASEAN-5 (2015–2025, USD Internasional)",
        subtitle: "Daya beli per penduduk lintas 11 tahun · bandingkan lompatan Indonesia terhadap Malaysia, Thailand, Vietnam, & Filipina.",
        unit: "",
        prefix: "$",
        decimals: 0,
      };
    }
    if (aseanMetric === "inf") {
      return {
        title: "Inflasi Konsumen (CPI) ASEAN-5 (2015–2025, %)",
        subtitle: "Perbandingan stabilitas harga hidup tahunan Indonesia vs empat negara tetangga utama ASEAN.",
        unit: "%",
        prefix: "",
        decimals: 2,
      };
    }
    if (aseanMetric === "unemp") {
      return {
        title: "Tingkat Pengangguran ASEAN-5 (2015–2025, % ILO)",
        subtitle: "Tren pengangguran standar ILO lintas 11 tahun · garis oranye tegas menandai posisi Indonesia.",
        unit: "%",
        prefix: "",
        decimals: 2,
      };
    }
    return {
      title: "Pertumbuhan Ekonomi (PDB) ASEAN-5 (2015–2025, %)",
      subtitle: "Laju pertumbuhan riil 11 tahun (termasuk guncangan 2020 & pemulihan) · Indonesia vs Malaysia, Thailand, Vietnam, & Filipina.",
      unit: "%",
      prefix: "",
      decimals: 2,
    };
  });
</script>

<div class="ext-charts-wrap">
  <div class="ext-filter-bar" role="group" aria-label="Saring grafik histori sinyal eksternal">
    <span class="ext-filter-lbl">Grafik Histori Panjang (PostgreSQL Live):</span>
    <button type="button" class="calm-tab" class:is-active={sectionFilter === "semua"} onclick={() => (sectionFilter = "semua")}>
      <span>Semua (7 Grafik)</span>
    </button>
    <button type="button" class="calm-tab" class:is-active={sectionFilter === "moneter"} onclick={() => (sectionFilter = "moneter")}>
      <span>Kurs &amp; Moneter (7–12 Thn)</span>
    </button>
    <button type="button" class="calm-tab" class:is-active={sectionFilter === "komoditas"} onclick={() => (sectionFilter = "komoditas")}>
      <span>Komoditas Global (12 Thn)</span>
    </button>
    <button type="button" class="calm-tab" class:is-active={sectionFilter === "iklim"} onclick={() => (sectionFilter = "iklim")}>
      <span>Iklim &amp; Hujan (9–17 Thn)</span>
    </button>
    <button type="button" class="calm-tab" class:is-active={sectionFilter === "asean"} onclick={() => (sectionFilter = "asean")}>
      <span>ASEAN-5 (11 Thn)</span>
    </button>
  </div>

  <div class="welfare-gallery-grid">
    {#if show("moneter") && history.fx_monetary.fx_labels.length > 0}
      <WelfareLineChart
        title={`Kurs Rupiah Bulanan: USD/IDR & SGD/IDR (${history.fx_monetary.fx_labels[0]?.slice(0, 4)}–${history.fx_monetary.fx_labels.at(-1)?.slice(0, 4)})`}
        subtitle={`Rata-rata bulanan (${history.fx_monetary.fx_labels.length} bulan) dari catatan harian ECB · gerakkan kursor/sentuh grafik untuk membaca kurs tiap bulan.`}
        scope="7 Tahun · Bulanan"
        source="ECB Reference Rates (Frankfurter API) · Agregasi Bulanan PostgreSQL Live"
        prefix="Rp"
        decimals={0}
        labels={history.fx_monetary.fx_labels}
        series={[
          { name: "USD/IDR", color: "var(--accent-clay)", values: history.fx_monetary.usdidr_monthly },
          { name: "SGD/IDR", color: "var(--brand-teal)", dashed: true, values: history.fx_monetary.sgdidr_monthly },
        ]}
      />
    {/if}

    {#if show("moneter") && history.fx_monetary.mon_labels.length > 0}
      <div class="ext-chart-slot">
        <div class="ext-mini-tabs">
          <button type="button" class="ext-pill" class:is-on={monMetric === "birate"} onclick={() => (monMetric = "birate")}>BI-Rate (%)</button>
          <button type="button" class="ext-pill" class:is-on={monMetric === "reer"} onclick={() => (monMetric = "reer")}>Indeks Daya Saing REER</button>
        </div>
        {#if monMetric === "birate"}
          <WelfareLineChart
            title="Suku Bunga Acuan Bank Indonesia · BI-Rate (2015–2026)"
            subtitle={`Seri 12 tahun (${history.fx_monetary.mon_labels.length} bulan): siklus penurunan era pandemi (3,50%) hingga pengetatan kembali menjaga Rupiah.`}
            scope="12 Tahun · BIS SDMX"
            source="Bank Indonesia via BIS SDMX (WS_CBPOL) · PostgreSQL Live"
            unit="%"
            decimals={2}
            labels={history.fx_monetary.mon_labels}
            series={[{ name: "BI-Rate (%)", color: "var(--brand-teal)", values: history.fx_monetary.bi_rate_monthly }]}
          />
        {:else}
          <WelfareLineChart
            title="Indeks Daya Saing Riil Rupiah · REER Indonesia (2015–2026)"
            subtitle="Nilai di atas 100 menandakan Rupiah riil lebih kuat terhadap 64 mitra dagang utama (berpengaruh pada daya saing ekspor)."
            scope="12 Tahun · BIS SDMX"
            source="BIS SDMX (WS_EER Indonesia, Indeks 2020=100) · PostgreSQL Live"
            decimals={1}
            referenceLines={[{ value: 100, label: "Basis 100", color: "var(--ink-muted)" }]}
            labels={history.fx_monetary.mon_labels}
            series={[{ name: "Indeks REER", color: "var(--accent-clay)", values: history.fx_monetary.reer_monthly }]}
          />
        {/if}
      </div>
    {/if}

    {#if show("komoditas") && history.commodities.labels.length > 0}
      <div class="ext-chart-slot">
        <div class="ext-mini-tabs">
          <button type="button" class="ext-pill" class:is-on={commGroupA === "cpo_alum"} onclick={() => (commGroupA = "cpo_alum")}>Sawit CPO &amp; Aluminium</button>
          <button type="button" class="ext-pill" class:is-on={commGroupA === "rubber"} onclick={() => (commGroupA = "rubber")}>Karet Alam TSR20</button>
        </div>
        {#if commGroupA === "cpo_alum"}
          <WelfareLineChart
            title="Komoditas Penggerak Mempawah: Sawit CPO & Aluminium (2015–2026)"
            subtitle={`Seri 12 tahun (${history.commodities.labels.length} bulan): langsung memengaruhi pendapatan kebun sawit Kalbar & ekonomi smelter alumina SGAR.`}
            scope="12 Tahun · USD/ton"
            source="World Bank Commodity Markets (Pink Sheet) · PostgreSQL Live"
            prefix="$"
            decimals={0}
            labels={history.commodities.labels}
            series={[
              { name: "Aluminium LME ($/ton)", color: "var(--brand-teal)", values: history.commodities.aluminum },
              { name: "Minyak Sawit CPO ($/ton)", color: "var(--accent-clay)", dashed: true, values: history.commodities.palm_oil },
            ]}
          />
        {:else}
          <WelfareLineChart
            title="Harga Karet Alam Global · TSR20 (2015–2026)"
            subtitle="Seri 12 tahun: cerminan langsung tekanan atau perbaikan harga getah petani karet rakyat pedalaman."
            scope="12 Tahun · USD/kg"
            source="World Bank Commodity Markets (Pink Sheet) · PostgreSQL Live"
            prefix="$"
            unit="/kg"
            decimals={2}
            labels={history.commodities.labels}
            series={[{ name: "Karet TSR20 ($/kg)", color: "var(--status-ok)", values: history.commodities.rubber }]}
          />
        {/if}
      </div>

      <div class="ext-chart-slot">
        <div class="ext-mini-tabs">
          <button type="button" class="ext-pill" class:is-on={commGroupB === "rice_urea"} onclick={() => (commGroupB = "rice_urea")}>Beras Dunia &amp; Pupuk Urea</button>
          <button type="button" class="ext-pill" class:is-on={commGroupB === "brent"} onclick={() => (commGroupB = "brent")}>Minyak Mentah Brent</button>
        </div>
        {#if commGroupB === "rice_urea"}
          <WelfareLineChart
            title="Tekanan Biaya Pangan & Tani: Beras Thai 5% & Pupuk Urea (2015–2026)"
            subtitle="Seri 12 tahun: lonjakan harga pupuk dunia & beras acuan global menjadi sinyal dini 1–3 bulan bagi belanja dapur dan biaya tanam."
            scope="12 Tahun · USD/ton"
            source="World Bank Commodity Markets (Pink Sheet) · PostgreSQL Live"
            prefix="$"
            decimals={0}
            labels={history.commodities.labels}
            series={[
              { name: "Beras Thai 5% ($/ton)", color: "var(--brand-teal)", values: history.commodities.rice },
              { name: "Pupuk Urea ($/ton)", color: "var(--accent-clay)", dashed: true, values: history.commodities.urea },
            ]}
          />
        {:else}
          <WelfareLineChart
            title="Harga Minyak Mentah Global · Brent (2015–2026)"
            subtitle="Seri 12 tahun: setiap kenaikan tajam menekan subsidi energi APBN dan ongkos solar melaut nelayan pesisir."
            scope="12 Tahun · USD/barel"
            source="World Bank Commodity Markets (Pink Sheet) · PostgreSQL Live"
            prefix="$"
            unit="/bbl"
            decimals={1}
            referenceLines={[{ value: 90, label: "Waspada $90", color: "var(--accent-clay)" }]}
            labels={history.commodities.labels}
            series={[{ name: "Minyak Brent ($/bbl)", color: "var(--accent-clay)", values: history.commodities.brent }]}
          />
        {/if}
      </div>
    {/if}

    {#if show("iklim") && history.climate.enso_labels.length > 0}
      <WelfareLineChart
        title={`Sinyal Iklim Global NOAA ENSO ONI (${history.climate.enso_labels[0]?.slice(0, 4)}–${history.climate.enso_labels.at(-1)?.slice(0, 4)})`}
        subtitle={`Seri 17 tahun (${history.climate.enso_labels.length} bulan): di atas +0,5°C memicu El Nino (kering/karhutla) dan di bawah -0,5°C memicu La Nina (hujan tinggi/banjir).`}
        scope="17 Tahun · NOAA CPC"
        source="NOAA Climate Prediction Center (Oceanic Nino Index) · PostgreSQL Live"
        unit=" °C"
        decimals={2}
        referenceLines={[
          { value: 0.5, label: "El Nino (+0,5°C)", color: "var(--accent-clay)" },
          { value: -0.5, label: "La Nina (-0,5°C)", color: "var(--brand-teal)" },
        ]}
        labels={history.climate.enso_labels}
        series={[{ name: "Anomali Suhu Laut ONI (°C)", color: "var(--ink-primary)", values: history.climate.enso_oni }]}
      />
    {/if}

    {#if show("iklim") && history.climate.rain_labels.length > 0}
      <WelfareLineChart
        title={`Rekam Curah Hujan Bulanan Kab. Mempawah (${history.climate.rain_labels[0]?.slice(0, 4)}–${history.climate.rain_labels.at(-1)?.slice(0, 4)})`}
        subtitle={`Seri 9 tahun (${history.climate.rain_labels.length} bulan): pola musim basah & puncak hujan ekstrem untuk mitigasi banjir pesisir dan kalender tanam padi.`}
        scope="9 Tahun · ERA5"
        source="Open-Meteo ERA5 Historical Archive (Koordinat Kab. Mempawah) · PostgreSQL Live"
        unit=" mm"
        decimals={0}
        labels={history.climate.rain_labels}
        series={[{ name: "Curah Hujan Bulanan (mm)", color: "var(--brand-teal)", values: history.climate.mempawah_rain_mm }]}
      />
    {/if}

    {#if show("asean") && history.asean.years.length > 0}
      <div class="ext-chart-slot ext-span-full">
        <div class="ext-mini-tabs">
          <button type="button" class="ext-pill" class:is-on={aseanMetric === "gdp"} onclick={() => (aseanMetric = "gdp")}>Pertumbuhan PDB (%)</button>
          <button type="button" class="ext-pill" class:is-on={aseanMetric === "ppp"} onclick={() => (aseanMetric = "ppp")}>PDB/Kapita PPP ($)</button>
          <button type="button" class="ext-pill" class:is-on={aseanMetric === "inf"} onclick={() => (aseanMetric = "inf")}>Inflasi CPI (%)</button>
          <button type="button" class="ext-pill" class:is-on={aseanMetric === "unemp"} onclick={() => (aseanMetric = "unemp")}>Pengangguran (%)</button>
        </div>
        <WelfareLineChart
          title={aseanMeta.title}
          subtitle={aseanMeta.subtitle}
          scope="11 Tahun · 5 Negara ASEAN"
          source="World Bank Open Data WDI (IDN, MYS, THA, VNM, PHL; 2015–2025) · PostgreSQL Live"
          prefix={aseanMeta.prefix}
          unit={aseanMeta.unit}
          decimals={aseanMeta.decimals}
          labels={history.asean.years}
          series={activeAseanSeries}
        />
      </div>
    {/if}
  </div>
</div>

<style>
  .ext-charts-wrap { margin-top: 1.15rem; }
  .ext-filter-bar {
    display: flex; flex-wrap: wrap; align-items: center; gap: 0.4rem;
    margin-bottom: 0.85rem;
  }
  .ext-filter-lbl { font-size: 0.82rem; font-weight: 700; color: var(--ink-secondary); margin-right: 0.2rem; }
  .ext-chart-slot { display: flex; flex-direction: column; gap: 0.35rem; }
  .ext-span-full { grid-column: 1 / -1; }
  .ext-mini-tabs { display: flex; flex-wrap: wrap; gap: 0.35rem; }
  .ext-pill {
    border: 1px solid var(--border-control); background: var(--bg-sheet);
    color: var(--ink-primary); border-radius: var(--radius-sm); padding: 0.36rem 0.72rem;
    font-size: 0.78rem; font-weight: 600; cursor: pointer; min-height: 44px;
  }
  .ext-pill:focus-visible { outline: 2px solid var(--brand-teal); outline-offset: 2px; }
  .ext-pill.is-on {
    background: var(--brand-fill); color: var(--on-brand-fill); border-color: var(--brand-fill);
  }
</style>
