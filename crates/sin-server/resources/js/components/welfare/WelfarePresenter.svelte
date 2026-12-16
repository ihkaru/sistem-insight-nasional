<script lang="ts">
  import AlertTriangle from "lucide-svelte/icons/alert-triangle";
  import HeartPulse from "lucide-svelte/icons/heart-pulse";
  import Badge from "@/components/ui/Badge.svelte";
  import PresentationStageShell from "@/components/deck/PresentationStageShell.svelte";
  import DtsenChoroplethMap from "@/components/welfare/DtsenChoroplethMap.svelte";
  import { buildExecutiveFaqItems } from "@/lib/executive-faq";
  import type { WelfareDashboardReport } from "@/lib/welfare-types";

  export interface WelfareSlideItem {
    id: string;
    kind: "cover" | "section" | "chart";
    kicker: string;
    title: string;
    speakerNote: string;
  }

  interface Props {
    report: WelfareDashboardReport;
    current: number;
    audienceOnly?: boolean;
    onChangeIndex: (idx: number) => void;
    onExit: () => void;
  }

  let { report, current, audienceOnly = false, onChangeIndex, onExit }: Props = $props();

  const faqs = $derived(buildExecutiveFaqItems(report));
  const faqTpak = $derived(faqs[0]);
  const faqDtsen = $derived(faqs[1]);
  const faqDiff = $derived(faqs[2]);
  const fmtInt = (n: number) => Math.round(n).toLocaleString("id-ID");

  const slides = $derived.by((): WelfareSlideItem[] => {
    const items: WelfareSlideItem[] = [
      {
        id: "cover",
        kind: "cover",
        kicker: `Forum Kesejahteraan & Kemiskinan Ekstrem · ${report.ref_area_name}`,
        title: "Mengukur Isi Dompet Warga, Bukan Sekadar Output PDRB",
        speakerNote: `Buka rapat dari vonis inti: ${report.headline_verdict.title}. ${report.headline_verdict.decision_rule}`,
      },
      {
        id: "faq-tpak",
        kind: "section",
        kicker: "Jawaban Rapat #1 · Ketenagakerjaan (Sakernas)",
        title: faqTpak.question,
        speakerNote: "Jelaskan TPAK dalam bahasa sehari-hari (69 dari 100 warga 15+ aktif kerja/mencari kerja) dan mengapa turunnya TPAK bersamaan dengan TPT tidak boleh dibaca terpisah dari kerja informal 57,39%.",
      },
      {
        id: "faq-dtsen",
        kind: "section",
        kicker: "Jawaban Rapat #2 · Tata Kelola Inpres No. 4/2025",
        title: faqDtsen.question,
        speakerNote: "Tegaskan bahwa input SIKS-NG & ground check PKH tidak hilang · wajib melewati validasi Dukcapil-Kemensos dan pemeringkatan ulang Desil per triwulan oleh BPS.",
      },
      {
        id: "faq-susenas",
        kind: "section",
        kicker: "Jawaban Rapat #3 · Susenas Makro vs DTSEN Nama-Alamat",
        title: faqDiff.question,
        speakerNote: "Luruskan beda fungsi data: Susenas (4,01%) untuk target makro RPJMD/TKPK, sedangkan DTSEN Desil 1 (5.980 KK / 20.376 jiwa) untuk penyasaran program desa & Dinsos.",
      },
      {
        id: "meters",
        kind: "section",
        kicker: "Ringkasan 6 Meteran Kesejahteraan",
        title: "Potret 5+1 Indikator Langsung di Dompet Warga Mempawah",
        speakerNote: "Pindai 6 meteran utama sekaligus tanpa perlu menggulir · soroti kotak bergaris merah/terakota yang butuh intervensi segera.",
      },
    ];
    if (report.macro_targets_2030) {
      items.push({
        id: "target-2030",
        kind: "chart",
        kicker: "Peta Jalan Target Makro 2015–2030",
        title: "Posisi 6 Indikator BPS Terhadap Target Resmi 2026–2030",
        speakerNote: "Pertegas 2 indikator sudah lampaui 2030 (Kemiskinan, TPT), 2 di atas target (IPM & LPE TW III 2026 sementara), dan 2 perlu percepatan (Gini & PDRB/Kapita).",
      });
    }
    if (report.dtsen_live) {
      items.push(
        {
          id: "dtsen-map",
          kind: "chart",
          kicker: `Peta Interaktif DTSEN Desil 1 · ${report.dtsen_live.villages_covered} Desa/Kel`,
          title: "Sebaran Spasial Keluarga Desil 1 Kab. Mempawah",
          speakerNote: "Klik salah satu desa di peta untuk melihat angka keluarga, belum menerima program, dan RTLH langsung di hadapan pimpinan.",
        },
        {
          id: "dtsen-priority",
          kind: "section",
          kicker: `Konvergensi & Prioritas Desa · Cut-off ${report.dtsen_live.updated_date}`,
          title: "Tangga Penerimaan Program & 6 Desa Prioritas Utama Desil 1",
          speakerNote: "Gunakan daftar 6 desa teratas dan tangga konvergensi 0-program sebagai dasar pengawalan Dinsos, DPMD, dan Camat.",
        }
      );
    }
    if (report.external_pressure_live) {
      items.push({
        id: "external",
        kind: "section",
        kicker: "Tekanan Eksternal · Kurs, Komoditas, & Iklim",
        title: "Faktor Eksternal yang Memengaruhi Harga Pangan & Daya Beli",
        speakerNote: "Tunjukkan sinyal eksternal (kurs, komoditas, cuaca/BMKG) sebagai dasar rapat koordinasi TPID mingguan.",
      });
    }
    items.push({
      id: "traps",
      kind: "section",
      kicker: "Penutup · Pagar Kejujuran & Tindak Lanjut Rapat",
      title: "3 Kewaspadaan Membaca Angka & Fokus Tindak Lanjut OPD",
      speakerNote: "Tutup paparan dengan 3 pagar metodologi dan arah gerak cepat bersama Bapperida, Dinsos, Diskominfo, dan BPS.",
    });
    return items;
  });
</script>

<PresentationStageShell
  channelId="kesejahteraan-5plus1"
  deckTitle="Paparan Kesejahteraan & DTSEN"
  exitLabel="Gulir Halaman"
  audiencePath="/kesejahteraan"
  {slides}
  {current}
  {audienceOnly}
  wideStage={true}
  {onChangeIndex}
  onExit={() => onExit()}
>
  {#snippet renderSlide(slide)}
    {#if slide.id === "cover"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h1>{slide.title}</h1>
      <div style="display:flex; align-items:center; gap:0.45rem; margin-bottom:0.7rem; flex-wrap:wrap">
        <Badge tone="warn"><AlertTriangle size={12} /> <span>{report.headline_verdict.status_label}</span></Badge>
        <Badge tone="ok"><HeartPulse size={12} /> <span>{report.available_count} Data Resmi Aktif</span></Badge>
      </div>
      <p class="deck-lead">{report.headline_verdict.summary}</p>
      <div class="deck-highlight-bar" style="margin-top:0.8rem">
        <strong>{report.headline_verdict.decision_rule}</strong>
      </div>
      <div class="deck-meta-row">
        <span>Wilayah: <strong>{report.ref_area_name}</strong></span>
        {#if report.dtsen_live}
          <span>DTSEN Desil 1: <strong>{fmtInt(report.dtsen_live.total_keluarga_mempawah)} KK · {fmtInt(report.dtsen_live.total_penduduk_mempawah)} Jiwa</strong></span>
        {/if}
        <span>Navigasi: <strong>Kiri / Kanan saja ({slides.length} slide)</strong></span>
      </div>

    {:else if slide.id === "faq-tpak" || slide.id === "faq-dtsen" || slide.id === "faq-susenas"}
      {@const item = slide.id === "faq-tpak" ? faqTpak : slide.id === "faq-dtsen" ? faqDtsen : faqDiff}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{item.question}</h2>
      <div class="deck-highlight-bar" style="margin-bottom:0.75rem">
        <strong>Inti 5 detik:</strong> {item.headline_answer}
      </div>
      <div class="deck-grid-2">
        <article class="deck-card">
          <span class="deck-card-lbl">Penjelasan Ringkas Berbasis Data</span>
          <ul class="deck-bullets">
            {#each item.bullets as b (b)}
              <li>{b}</li>
            {/each}
          </ul>
        </article>
        <article class="deck-card is-ok">
          <span class="deck-card-lbl">Tindak Lanjut Rapat &amp; Dasar Resmi</span>
          <p class="deck-body" style="margin:0.35rem 0 0">{item.action_hint}</p>
          <footer class="data-source-footer" style="margin-top:auto">
            <strong>Sumber:</strong> {item.source}
          </footer>
        </article>
      </div>

    {:else if slide.id === "meters"}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3">
        {#each report.meters as m (m.id)}
          <article class="deck-card" class:is-alert={m.status === "alert"} class:is-ok={m.status === "ok"}>
            <div style="display:flex; justify-content:space-between; gap:0.35rem; align-items:center">
              <span class="deck-card-lbl">{m.code} · {m.title}</span>
            </div>
            <strong class="deck-card-val">{m.metrics[0]?.value ?? "-"}</strong>
            <p class="deck-card-sub"><strong>{m.metrics[0]?.label}:</strong> {m.status_label}</p>
            <p class="deck-card-sub deck-card-extra">{m.takeaway}</p>
          </article>
        {/each}
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> {report.provenance_note}
      </footer>

    {:else if slide.id === "target-2030" && report.macro_targets_2030}
      {@const tr = report.macro_targets_2030}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3">
        {#each tr.indicators as ind (ind.id)}
          <article class="deck-card" class:is-ok={ind.tone === "ok"} class:is-alert={ind.tone !== "ok"}>
            <div style="display:flex; justify-content:space-between; gap:0.3rem; align-items:center; flex-wrap:wrap">
              <span class="deck-card-lbl">{ind.short_name}</span>
              <Badge tone={ind.tone === "ok" ? "ok" : "warn"}>{ind.status_label}</Badge>
            </div>
            <strong class="deck-card-val">
              {ind.latest_actual.toLocaleString("id-ID", { minimumFractionDigits: ind.decimals, maximumFractionDigits: ind.decimals })}{ind.unit}
            </strong>
            <p class="deck-card-sub">Aktual {ind.latest_period} · Target 2026: <strong>{ind.target_2026_label}</strong> · 2030: <strong>{ind.target_2030_label}</strong></p>
            <p class="deck-card-sub deck-card-extra">{ind.gap_summary}</p>
          </article>
        {/each}
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> {tr.source_actual} · {tr.source_target}
      </footer>

    {:else if slide.id === "dtsen-map" && report.dtsen_live}
      {@const d = report.dtsen_live}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-4" style="margin-bottom:0.55rem">
        <div class="deck-card is-alert"><span class="deck-card-lbl">Keluarga Desil 1</span><strong class="deck-card-val">{fmtInt(d.total_keluarga_mempawah)} KK</strong></div>
        <div class="deck-card"><span class="deck-card-lbl">Penduduk Desil 1</span><strong class="deck-card-val">{fmtInt(d.total_penduduk_mempawah)}</strong></div>
        <div class="deck-card"><span class="deck-card-lbl">Lansia / Disabilitas</span><strong class="deck-card-val">{fmtInt(d.total_lansia_mempawah)} / {fmtInt(d.total_disabilitas_mempawah)}</strong></div>
        <div class="deck-card is-ok"><span class="deck-card-lbl">Cut-off Resmi</span><strong class="deck-card-val">{d.updated_date}</strong></div>
      </div>
      <div class="deck-map-fit"><DtsenChoroplethMap dtsen={d} /></div>

    {:else if slide.id === "dtsen-priority" && report.dtsen_live}
      {@const d = report.dtsen_live}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        <article class="deck-card">
          <span class="deck-card-lbl">Tangga Konvergensi Program Bantuan</span>
          <ul class="deck-bullets">
            {#each (d.convergence_ladder ?? []).slice(0, 5) as tier (tier.id)}
              <li><strong>{tier.label}:</strong> {fmtInt(tier.keluarga)} KK ({tier.share_pct.toFixed(1).replace(".", ",")}%)</li>
            {/each}
          </ul>
        </article>
        <article class="deck-card is-alert">
          <span class="deck-card-lbl">6 Desa Prioritas Teratas Desil 1</span>
          <ul class="deck-bullets">
            {#each d.priority_villages.slice(0, 6) as v (`${v.bps_code}-${v.desa}`)}
              <li><strong>{v.desa} ({v.kecamatan}):</strong> {fmtInt(v.keluarga)} KK · {fmtInt(v.belum_program)} blm program · {fmtInt(v.rtlh)} RTLH</li>
            {/each}
          </ul>
        </article>
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> Kemenko PM · Dashboard DTSEN Desil 1 (Versi {d.versi_data}, cut-off {d.updated_date})
      </footer>

    {:else if slide.id === "external" && report.external_pressure_live}
      {@const ext = report.external_pressure_live}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-3">
        {#each [...ext.cost_of_living_cards.slice(0, 2), ...ext.farmer_income_cards.slice(0, 2), ...ext.climate_warning_cards.slice(0, 2)] as c (c.id)}
          <article class="deck-card">
            <span class="deck-card-lbl">{c.category} · {c.period}</span>
            <strong class="deck-card-val">{c.value}</strong>
            <p class="deck-card-sub"><strong>{c.label}:</strong> {c.impact_on_warga}</p>
          </article>
        {/each}
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> PostgreSQL Live (ECB/Frankfurter, BIS, World Bank, NOAA, Open-Meteo, BMKG, SP2KP)
      </footer>

    {:else}
      <div class="deck-kicker">{slide.kicker}</div>
      <h2>{slide.title}</h2>
      <div class="deck-grid-2">
        <article class="deck-card is-alert">
          <span class="deck-card-lbl">3 Jebakan Membaca Angka Statistik</span>
          <ul class="deck-bullets">
            {#each report.traps.slice(0, 3) as trap (trap.id)}
              <li><strong>{trap.title}:</strong> {trap.rule}</li>
            {/each}
          </ul>
        </article>
        <article class="deck-card is-ok">
          <span class="deck-card-lbl">Fokus Tindak Lanjut Lintas OPD</span>
          <ul class="deck-bullets">
            {#each report.roadmap_gaps.slice(0, 3) as gap (gap.id)}
              <li><strong>{gap.meter_label}:</strong> {gap.indicator_title} ({gap.target_window})</li>
            {/each}
          </ul>
        </article>
      </div>
      <footer class="data-source-footer" style="margin-top:0.65rem">
        <strong>Sumber:</strong> Kontrak Metodologi BPS Kab. Mempawah &amp; Forum SDI Mempawah
      </footer>
    {/if}
  {/snippet}
</PresentationStageShell>
