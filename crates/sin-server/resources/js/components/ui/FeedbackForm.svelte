<script lang="ts">
  import Send from "lucide-svelte/icons/send";
  import { currentTaxonomy } from "@/lib/roles";

  interface Props {
    slug: string;
    surface?: "article" | "deck" | "calendar" | "roadmap";
    heading?: string;
    intro?: string;
    showVerdict?: boolean;
    defaultVerdict?: string;
    prefillComment?: string;
    placeholder?: string;
    submitLabel?: string;
    feedbackCount?: number;
    expertGuide?: boolean;
  }

  let {
    slug,
    surface = "article",
    heading = "Konfirmasi & Masukan Lapangan",
    intro = "Apakah angka, bahasa, dan rekomendasinya sudah cocok untuk rapat di Mempawah? Tuliskan koreksi atau konteks lapangan Anda di sini.",
    showVerdict = true,
    defaultVerdict = "layak_pakai",
    prefillComment = "",
    placeholder = "Contoh: Angka industri pengolahan naik karena pabrik X mulai berproduksi TW I 2026; mohon persingkat tabel Bagian 2.",
    submitLabel = "Kirim Konfirmasi & Masukan",
    feedbackCount = 0,
    expertGuide = false,
  }: Props = $props();

  let verdict = $state("layak_pakai");
  let reviewerRole = $state("BPS Mempawah");
  let reviewerOrg = $state("");
  let comment = $state("");
  let websiteHp = $state("");
  let submitting = $state(false);
  let statusKind = $state<"" | "ok" | "err">("");
  let statusMsg = $state("");

  const verdicts = $derived(currentTaxonomy()?.feedback_verdicts ?? []);
  const reviewerRoles = $derived(currentTaxonomy()?.feedback_reviewer_roles ?? []);

  $effect(() => {
    verdict = defaultVerdict;
  });

  $effect(() => {
    comment = prefillComment;
  });

  async function onSubmit(ev: SubmitEvent) {
    ev.preventDefault();
    if (comment.trim().length < 3) {
      statusKind = "err";
      statusMsg = "Mohon tuliskan masukan atau konfirmasi minimal 3 karakter.";
      return;
    }
    submitting = true;
    statusKind = "";
    statusMsg = "";
    try {
      const resp = await fetch("/api/v1/public/feedback", {
        method: "POST",
        headers: { "Content-Type": "application/json", Accept: "application/json" },
        body: JSON.stringify({
          article_slug: slug,
          verdict,
          reviewer_role: reviewerRole,
          reviewer_org: reviewerOrg.trim() || null,
          comment: comment.trim(),
          surface,
          website_hp: websiteHp.trim() || null,
        }),
      });
      const data = await resp.json().catch(() => ({}));
      if (!resp.ok) {
        statusKind = "err";
        statusMsg = data.message || "Gagal menyimpan masukan. Mohon periksa isian Anda.";
      } else {
        statusKind = "ok";
        statusMsg = `Terima kasih! Masukan Anda tersimpan (ID ${data.feedback_id || "tercatat"}) dan langsung diterima tim penyusun BPS Mempawah untuk ditindaklanjuti.`;
        comment = "";
      }
    } catch {
      statusKind = "err";
      statusMsg = "Koneksi ke server terputus. Silakan coba kirim ulang.";
    } finally {
      submitting = false;
    }
  }
</script>

<section id="konfirmasi" class="feedback-card" aria-label={heading}>
  <h2>{heading}</h2>
  {#if expertGuide}
    <div class="honesty-strip" style="margin: 0.5rem 0 0.85rem;">
      <strong>Panduan Singkat Pengisian Pakar (3 Poin Cukup):</strong> (1) Apa faktor pendorong atau penghambat utama di Mempawah? (2) Adakah catatan metodologi atau ketidaksesuaian angka? (3) Program OPD atau desa apa yang paling terkait?
    </div>
  {/if}
  <p class="feedback-intro">
    {intro}
    {#if feedbackCount > 0}
      <br /><strong>Sudah ada {feedbackCount} masukan tercatat pada bagian ini.</strong>
    {/if}
  </p>

  <form onsubmit={onSubmit} novalidate>
    <div class="hp-field" aria-hidden="true">
      <input type="text" bind:value={websiteHp} tabindex="-1" autocomplete="off" />
    </div>

    {#if showVerdict}
      <fieldset style="border: 0; padding: 0; margin: 0 0 0.9rem;">
        <legend style="font-size: 0.84rem; font-weight: 700; color: var(--ink-secondary); margin-bottom: 0.45rem;">Penilaian Cepat</legend>
        <div class="verdict-grid">
          {#each verdicts as item (item.key)}
            <label class="verdict-option">
              <input type="radio" name="verdict-{slug}" value={item.key} bind:group={verdict} />
              <span>{item.label}</span>
            </label>
          {/each}
        </div>
      </fieldset>
    {/if}

    <div class="form-row">
      <div class="field">
        <label for="role-{slug}">Peran Peninjau</label>
        <select id="role-{slug}" bind:value={reviewerRole}>
          {#each reviewerRoles as rr (rr.key)}
            <option value={rr.key}>{rr.label}</option>
          {/each}
        </select>
      </div>
      <div class="field">
        <label for="org-{slug}">Unit / OPD / Desa (Opsional)</label>
        <input id="org-{slug}" type="text" maxlength="120" bind:value={reviewerOrg} placeholder="Mis. Tim Neraca, BPKAD, Desa Sejegi" />
      </div>
    </div>

    <div class="field">
      <label for="comment-{slug}">Masukan Tulisan Bebas</label>
      <textarea id="comment-{slug}" required minlength="3" maxlength="4000" bind:value={comment} {placeholder}></textarea>
    </div>

    <div class="privacy-guard-note">
      <strong>Perlindungan Data Pribadi (UU 27/2022 PDP):</strong> Mohon <strong>jangan menuliskan NIK, nomor KK, nomor HP pribadi, atau nama warga individu</strong>. Sistem otomatis menolak isian yang mengandung data pribadi.
    </div>

    <button type="submit" class="btn btn-primary" disabled={submitting}>
      <Send size={15} />
      <span>{submitting ? "Menyimpan..." : submitLabel}</span>
    </button>

    {#if statusMsg}
      <div class="feedback-status {statusKind === 'ok' ? 'is-ok' : 'is-err'}" role="status" aria-live="polite">
        {statusMsg}
      </div>
    {/if}
  </form>
</section>
