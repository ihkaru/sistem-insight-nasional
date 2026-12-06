<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import { fly, fade } from "svelte/transition";
  import X from "lucide-svelte/icons/x";
  import ExternalLink from "lucide-svelte/icons/external-link";
  import CalendarCheck2 from "lucide-svelte/icons/calendar-check-2";
  import Badge from "@/components/ui/Badge.svelte";
  import FeedbackForm from "@/components/ui/FeedbackForm.svelte";
  import type { TimelineItem } from "@/lib/types";
  import { formatCountdown, formatShortIdDate } from "@/lib/timeline-math";

  interface Props {
    item: TimelineItem | null;
    onClose: () => void;
  }

  let { item, onClose }: Props = $props();

  function onKeydown(ev: KeyboardEvent) {
    if (ev.key === "Escape" && item) onClose();
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if item}
  <div
    class="tl-backdrop"
    role="presentation"
    transition:fade={{ duration: 150 }}
    onclick={(ev) => { if (ev.target === ev.currentTarget) onClose(); }}
  >
    <div
      class="tl-drawer"
      role="dialog"
      aria-modal="true"
      aria-label={item.title}
      transition:fly={{ x: 40, duration: 200 }}
    >
      <div style="display:flex; align-items:center; justify-content:space-between; gap:0.5rem; margin-bottom:0.85rem;">
        <div class="card-meta" style="margin:0;">
          <Badge tone="neutral">{item.id}</Badge>
          <Badge tone={item.source_kind === "human" ? "warn" : "ok"}>{item.source_label}</Badge>
          <Badge tone={item.date_certainty === "resmi" ? "ok" : "warn"}>{item.date_certainty_label}</Badge>
        </div>
        <button type="button" class="btn btn-quiet btn-compact" onclick={onClose} aria-label="Tutup panel detail">
          <X size={16} />
        </button>
      </div>

      <h2 style="font-family:var(--font-serif); font-size:1.45rem; line-height:1.22; margin:0 0 0.6rem;">{item.title}</h2>
      <p style="margin:0 0 1rem; color:var(--ink-secondary); font-size:0.94rem;">{item.summary}</p>

      <div class="kpi-strip" style="margin:0 0 1rem; grid-template-columns:1fr 1fr;">
        <div class="kpi-tile">
          <div class="kpi-label">Tanggal Mulai</div>
          <div class="kpi-value" style="font-size:1.05rem;">{formatShortIdDate(item.start_date)}</div>
          <div class="kpi-note">{item.schedule_label}</div>
        </div>
        <div class="kpi-tile">
          <div class="kpi-label">Tenggat Akhir</div>
          <div class="kpi-value" style="font-size:1.05rem;">{formatShortIdDate(item.end_date)}</div>
          <div class="kpi-note">{item.status === "done" ? "Selesai" : formatCountdown(item.days_remaining)}</div>
        </div>
      </div>

      <div style="display:flex; flex-direction:column; gap:0.45rem; font-size:0.88rem; margin-bottom:1rem;">
        <div><strong>Peran terlibat:</strong> {item.role_labels.join(", ")}</div>
        {#if item.legal_basis.length > 0}
          <div><strong>Dasar hukum:</strong> {item.legal_basis.join(" · ")}</div>
        {/if}
        {#if item.gate}
          <div><strong>Gerbang kontrol:</strong> {item.gate}</div>
        {/if}
        {#if item.unmet_dependencies.length > 0}
          <div><strong>Menunggu prasyarat:</strong> {item.unmet_dependencies.join(", ")}</div>
        {/if}
      </div>

      {#if item.labels.length > 0}
        <div class="card-meta" style="margin-bottom:1rem;">
          {#each item.labels as lbl}<Badge tone="neutral">{lbl}</Badge>{/each}
        </div>
      {/if}

      {#if item.next_actions.length > 0}
        <div style="margin-bottom:1rem;">
          <div class="control-label" style="margin-bottom:0.35rem;">Langkah Berikutnya</div>
          <ul style="margin:0; padding-left:1.2rem; font-size:0.88rem; color:var(--ink-secondary);">
            {#each item.next_actions as act}<li>{act}</li>{/each}
          </ul>
        </div>
      {/if}

      {#if item.related_url}
        <div style="margin-bottom:1.15rem;">
          {#if item.related_url.startsWith("/deck/")}
            <a href={item.related_url} class="btn btn-teal">
              <ExternalLink size={15} />
              <span>{item.related_label || "Buka Bahan Terkait"}</span>
            </a>
          {:else}
            <Link href={item.related_url} class="btn btn-teal">
              <CalendarCheck2 size={15} />
              <span>{item.related_label || "Buka Bahan Terkait"}</span>
            </Link>
          {/if}
        </div>
      {/if}

      <FeedbackForm
        slug={item.source_kind === "calendar" ? "kalender-tenggat" : "peta-jalan"}
        surface={item.source_kind === "calendar" ? "calendar" : "roadmap"}
        heading={item.source_kind === "calendar" ? "Konfirmasi Tanggal Lokal" : "Catat Progres Lapangan"}
        intro="Koreksi tanggal rapat lokal atau catat progres lapangan untuk item ini — tersimpan permanen."
        showVerdict={false}
        defaultVerdict="tambah_konteks"
        prefillComment={`[${item.id}] ${item.title} — `}
        submitLabel="Simpan Catatan"
      />
    </div>
  </div>
{/if}
