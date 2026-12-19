<script lang="ts">
  import Laptop from "lucide-svelte/icons/laptop";
  import LogOut from "lucide-svelte/icons/log-out";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime } from "@/lib/auth-api";
  import type { AuthSessionInfo } from "@/lib/auth-types";

  interface Props {
    onLoggedOut: () => void;
  }

  let { onLoggedOut }: Props = $props();

  let sessions = $state<AuthSessionInfo[]>([]);
  let currentPassword = $state("");
  let newPassword = $state("");
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);

  $effect(() => {
    void loadSessions();
  });

  async function loadSessions() {
    const res = await authFetch<{ items: AuthSessionInfo[] }>("/api/v1/auth/sessions");
    if (res.ok && res.data) sessions = res.data.items;
  }

  async function revokeSession(id: string, isCurrent: boolean) {
    busy = true;
    errorMsg = null;
    const res = await authFetch(`/api/v1/auth/sessions/${id}`, { method: "DELETE" });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal mencabut sesi.";
      return;
    }
    if (isCurrent) {
      onLoggedOut();
    } else {
      okMsg = "Sesi perangkat dicabut.";
      await loadSessions();
    }
  }

  async function revokeAll() {
    busy = true;
    const res = await authFetch("/api/v1/auth/sessions/revoke-all", { method: "POST" });
    busy = false;
    if (res.ok) onLoggedOut();
    else errorMsg = res.error ?? "Gagal keluar dari semua perangkat.";
  }

  async function onChangePassword(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<{ message?: string }>("/api/v1/auth/password/change", {
      method: "POST",
      body: JSON.stringify({ current_password: currentPassword, new_password: newPassword }),
    });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal memperbarui kata sandi.";
      return;
    }
    currentPassword = "";
    newPassword = "";
    okMsg = res.data?.message ?? "Kata sandi diperbarui.";
    await loadSessions();
  }
</script>

<section class="auth-panel">
  <h2>Sesi Aktif &amp; Keamanan Sandi</h2>
  <p class="auth-muted">
    Sesi disimpan ter-hash SHA-256 di server. Anda dapat mencabut perangkat mencurigakan kapan saja.
  </p>

  {#if errorMsg}
    <div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>
  {/if}
  {#if okMsg}
    <div class="auth-alert is-ok"><ShieldCheck size={16} /><span>{okMsg}</span></div>
  {/if}

  <div class="auth-grid" style="margin-bottom:1.1rem">
    {#each sessions as s (s.session_id)}
      <article class="auth-item-card">
        <div style="display:flex; justify-content:space-between; gap:0.5rem; align-items:center">
          <span style="display:inline-flex; align-items:center; gap:0.35rem; font-weight:600">
            <Laptop size={14} /> Perangkat
          </span>
          <Badge tone={s.is_current ? "ok" : "neutral"}>{s.is_current ? "Sesi Ini" : "Aktif"}</Badge>
        </div>
        <div class="auth-muted" style="margin:0">
          IP tersamarkan: <code>{s.ip_masked ?? "–"}</code><br />
          Terakhir aktif: {formatShortTime(s.last_seen_at)}<br />
          Berakhir: {formatShortTime(s.expires_at)}<br />
          Peramban: {s.user_agent ? s.user_agent.slice(0, 72) : "–"}
        </div>
        <button type="button" class="auth-btn" disabled={busy} onclick={() => revokeSession(s.session_id, s.is_current)}>
          <LogOut size={14} /><span>{s.is_current ? "Keluar" : "Cabut Sesi"}</span>
        </button>
      </article>
    {/each}
  </div>

  <div class="auth-btn-row" style="margin-bottom:1.25rem">
    <button type="button" class="auth-btn is-danger" disabled={busy} onclick={revokeAll}>
      <LogOut size={15} /><span>Keluar dari Semua Perangkat</span>
    </button>
  </div>

  <form onsubmit={onChangePassword} style="border-top:1px solid var(--border-rule); padding-top:1rem">
    <h2>Ganti Kata Sandi</h2>
    <p class="auth-muted">Minimal 10 karakter (NIST SP 800-63B). Mengganti sandi otomatis mencabut seluruh sesi perangkat lain.</p>
    <div class="auth-form-grid">
      <label class="auth-field">
        <span>Kata Sandi Saat Ini</span>
        <input type="password" required bind:value={currentPassword} autocomplete="current-password" />
      </label>
      <label class="auth-field">
        <span>Kata Sandi Baru</span>
        <input type="password" required minlength="10" maxlength="128" bind:value={newPassword} autocomplete="new-password" />
      </label>
    </div>
    <div class="auth-btn-row" style="margin-top:0.8rem">
      <button type="submit" class="auth-btn is-primary" disabled={busy}>Simpan Kata Sandi Baru</button>
    </div>
  </form>
</section>
