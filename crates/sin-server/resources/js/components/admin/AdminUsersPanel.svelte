<script lang="ts">
  import KeyRound from "lucide-svelte/icons/key-round";
  import Lock from "lucide-svelte/icons/lock";
  import RefreshCw from "lucide-svelte/icons/refresh-cw";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import Users from "lucide-svelte/icons/users";
  import Badge from "@/components/ui/Badge.svelte";
  import { authFetch, formatShortTime, statusTone } from "@/lib/auth-api";
  import type { AuthUserPublic } from "@/lib/auth-types";

  interface Props {
    adminEnvKey: string;
    canMutate: boolean;
    onChanged: () => void;
  }

  let { adminEnvKey, canMutate, onChanged }: Props = $props();

  let users = $state<AuthUserPublic[]>([]);
  let statusFilter = $state("all");
  let queryText = $state("");
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);
  let recoveryCode = $state<{ userEmail: string; token: string; expiresAt: string } | null>(null);

  $effect(() => {
    void statusFilter;
    void loadUsers();
  });

  async function loadUsers() {
    const qs = new URLSearchParams();
    if (statusFilter !== "all") qs.set("status", statusFilter);
    if (queryText.trim()) qs.set("q", queryText.trim());
    const res = await authFetch<{ items: AuthUserPublic[] }>(
      `/api/v1/admin/auth/users?${qs.toString()}`,
      {},
      adminEnvKey
    );
    if (res.ok && res.data) {
      users = res.data.items;
      errorMsg = null;
    } else {
      errorMsg = res.error;
    }
  }

  async function updateUser(u: AuthUserPublic, payload: Record<string, unknown>, label: string) {
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch(
      `/api/v1/admin/auth/users/${u.user_id}`,
      { method: "PATCH", body: JSON.stringify(payload) },
      adminEnvKey
    );
    busy = false;
    if (!res.ok) {
      errorMsg = res.error;
      return;
    }
    okMsg = `${label} untuk ${u.email} berhasil.`;
    await loadUsers();
    onChanged();
  }

  async function unlockUser(u: AuthUserPublic) {
    busy = true;
    const res = await authFetch(
      `/api/v1/admin/auth/users/${u.user_id}/unlock`,
      { method: "POST" },
      adminEnvKey
    );
    busy = false;
    if (!res.ok) errorMsg = res.error;
    else {
      okMsg = `Lockout login dibuka untuk ${u.email}.`;
      await loadUsers();
      onChanged();
    }
  }

  async function issueRecovery(u: AuthUserPublic) {
    busy = true;
    recoveryCode = null;
    const res = await authFetch<{ raw_token: string; expires_at: string }>(
      `/api/v1/admin/auth/users/${u.user_id}/recovery-token`,
      { method: "POST" },
      adminEnvKey
    );
    busy = false;
    if (!res.ok || !res.data) errorMsg = res.error;
    else recoveryCode = { userEmail: u.email, token: res.data.raw_token, expiresAt: res.data.expires_at };
  }

  async function revokeAll(u: AuthUserPublic) {
    busy = true;
    const res = await authFetch<{ revoked_keys: number; revoked_sessions: number }>(
      `/api/v1/admin/auth/users/${u.user_id}/revoke-all`,
      { method: "POST" },
      adminEnvKey
    );
    busy = false;
    if (!res.ok || !res.data) errorMsg = res.error;
    else {
      okMsg = `Dicabut paksa: ${res.data.revoked_keys} kunci & ${res.data.revoked_sessions} sesi (${u.email}).`;
      await loadUsers();
      onChanged();
    }
  }
</script>

<section class="auth-panel">
  <div style="display:flex; justify-content:space-between; gap:0.65rem; flex-wrap:wrap; align-items:center">
    <h2 style="display:flex; align-items:center; gap:0.45rem; margin:0"><Users size={18} /> Manajemen Pengguna</h2>
    <div class="auth-btn-row">
      <select bind:value={statusFilter} class="auth-btn" aria-label="Filter status pengguna">
        <option value="all">Semua Status</option>
        <option value="active">Aktif</option>
        <option value="pending_approval">Menunggu Persetujuan</option>
        <option value="suspended">Ditangguhkan</option>
        <option value="deactivated">Nonaktif</option>
      </select>
      <input
        type="search"
        bind:value={queryText}
        placeholder="Cari email/nama/instansi..."
        style="min-height:44px; padding:0.4rem 0.7rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-page); color:var(--ink-primary)"
      />
      <button type="button" class="auth-btn" onclick={loadUsers}><RefreshCw size={14} /><span>Muat</span></button>
    </div>
  </div>

  {#if errorMsg}<div class="auth-alert is-err"><ShieldAlert size={16} /><span>{errorMsg}</span></div>{/if}
  {#if okMsg}<div class="auth-alert is-ok"><ShieldCheck size={16} /><span>{okMsg}</span></div>{/if}
  {#if recoveryCode}
    <div class="auth-secret-box" role="status">
      <strong>Kode Pemulihan Satu Kali untuk {recoveryCode.userEmail}</strong>
      <div class="auth-mono" style="margin-top:0.35rem; word-break:break-all">{recoveryCode.token}</div>
      <div class="auth-muted" style="margin:0.25rem 0 0">Berlaku hingga {formatShortTime(recoveryCode.expiresAt)}. Serahkan melalui kanal terverifikasi.</div>
    </div>
  {/if}

  <div class="auth-table-wrap" style="margin-top:0.85rem">
    <table class="auth-table" data-ui-chrome>
      <thead>
        <tr>
          <th>Pengguna &amp; Instansi</th>
          <th>Peran / Status</th>
          <th>Kuota &amp; Login</th>
          <th>Aksi Admin</th>
        </tr>
      </thead>
      <tbody>
        {#each users as u (u.user_id)}
          <tr>
            <td>
              <strong>{u.full_name}</strong><br />
              <span class="auth-mono">{u.email}</span><br />
              <span class="auth-muted" style="margin:0">{u.organization}</span>
            </td>
            <td>
              <Badge tone="neutral">{u.role}</Badge>
              <Badge tone={statusTone(u.status)}>{u.status}</Badge>
              {#if u.locked_until}<br /><Badge tone="err">Terkunci</Badge>{/if}
            </td>
            <td class="auth-mono">
              maks {u.max_api_keys} kunci<br />
              gagal: {u.failed_login_attempts}<br />
              {formatShortTime(u.last_login_at)}
            </td>
            <td>
              {#if canMutate}
                <div class="auth-btn-row">
                  {#if u.status !== "active"}
                    <button type="button" class="auth-btn is-primary" disabled={busy} onclick={() => updateUser(u, { status: "active" }, "Aktivasi")}>Aktifkan</button>
                  {:else if u.role !== "super_admin"}
                    <button type="button" class="auth-btn is-danger" disabled={busy} onclick={() => updateUser(u, { status: "suspended", suspend_reason: "Penangguhan oleh administrator" }, "Penangguhan")}>Tangguhkan</button>
                  {/if}
                  {#if u.locked_until}
                    <button type="button" class="auth-btn" disabled={busy} onclick={() => unlockUser(u)}><Lock size={13} /><span>Buka Kunci</span></button>
                  {/if}
                  <button type="button" class="auth-btn" disabled={busy} onclick={() => issueRecovery(u)}><KeyRound size={13} /><span>Kode Reset</span></button>
                  <button type="button" class="auth-btn" disabled={busy} onclick={() => revokeAll(u)}>Cabut Semua</button>
                </div>
              {:else}
                <span class="auth-muted">Mode baca (operator)</span>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>
