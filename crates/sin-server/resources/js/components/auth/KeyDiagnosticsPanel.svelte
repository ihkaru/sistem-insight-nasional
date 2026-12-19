<script lang="ts">
  import Search from "lucide-svelte/icons/search";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { KeyDiagnosisReport } from "@/lib/auth-types";

  let keyInput = $state("");
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let report = $state<KeyDiagnosisReport | null>(null);

  async function onDiagnose(ev: SubmitEvent) {
    ev.preventDefault();
    if (!keyInput.trim()) return;
    busy = true;
    errorMsg = null;
    report = null;
    const res = await authFetch<KeyDiagnosisReport>("/api/v1/auth/diagnose", {
      method: "POST",
      body: JSON.stringify({ api_key: keyInput.trim() }),
    });
    busy = false;
    if (!res.ok || !res.data) {
      errorMsg = res.error ?? "Gagal mendiagnosis kunci.";
      return;
    }
    report = res.data;
  }
</script>

<section class="auth-panel">
  <h2>Diagnostik &amp; Pemecahan Masalah API Key</h2>
  <p class="auth-muted">
    Tempel API key yang bermasalah untuk mengecek struktur, <em>checksum</em> CRC32, status aktif/rotasi/suspensi, dan batas kuota tanpa menyimpan kunci mentah ke log.
  </p>
  <form onsubmit={onDiagnose} class="auth-form-grid">
    <label class="auth-field auth-span">
      <span>API Key yang Ingin Diperiksa</span>
      <input type="password" required bind:value={keyInput} placeholder="sin_live_..." autocomplete="off" />
    </label>
    <div class="auth-btn-row auth-span">
      <button type="submit" class="auth-btn is-primary" disabled={busy}>
        <Search size={15} /><span>{busy ? "Memeriksa..." : "Jalankan Diagnostik"}</span>
      </button>
    </div>
  </form>

  {#if errorMsg}
    <div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>
  {/if}

  {#if report}
    <div class="auth-item-card" style="margin-top:0.9rem">
      <div style="display:flex; gap:0.5rem; flex-wrap:wrap; align-items:center">
        <Badge tone={statusTone(report.status)}>{report.status}</Badge>
        <Badge tone={report.checksum_ok ? "ok" : "err"}>CRC32: {report.checksum_ok ? "Valid" : "Gagal"}</Badge>
        <Badge tone="neutral">Format: {report.format_version}</Badge>
      </div>
      {#each report.hints as h (h)}
        <div class="auth-muted" style="margin:0; display:flex; align-items:flex-start; gap:0.4rem">
          <ShieldCheck size={14} /><span>{h}</span>
        </div>
      {/each}
      {#if report.metadata}
        <div class="auth-muted" style="margin:0">
          Aplikasi: <strong>{report.metadata.app_name}</strong> ({report.metadata.key_prefix}…)<br />
          Kuota: {report.metadata.rate_limit_per_min}/mnt · Error terakhir: <code>{report.metadata.last_error_code ?? "–"}</code><br />
          Kedaluwarsa: {formatShortTime(report.metadata.expires_at)}
        </div>
      {/if}
    </div>
  {/if}
</section>
