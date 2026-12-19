<script lang="ts">
  import History from "lucide-svelte/icons/history";
  import KeyRound from "lucide-svelte/icons/key-round";
  import LifeBuoy from "lucide-svelte/icons/life-buoy";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import Users from "lucide-svelte/icons/users";
  import AppShell from "@/components/layout/AppShell.svelte";
  import AdminUsersPanel from "@/components/admin/AdminUsersPanel.svelte";
  import AdminKeysPanel from "@/components/admin/AdminKeysPanel.svelte";
  import AdminIncidentsPanel from "@/components/admin/AdminIncidentsPanel.svelte";
  import AdminAuditLogPanel from "@/components/admin/AdminAuditLogPanel.svelte";
  import { authFetch, setCsrfToken } from "@/lib/auth-api";
  import type { AdminAuthOverview, AuthUserPublic } from "@/lib/auth-types";

  let tab = $state<"users" | "keys" | "incidents" | "audit">("users");
  let adminEnvKey = $state("");
  let overview = $state<AdminAuthOverview | null>(null);
  let sessionRole = $state<string | null>(null);
  let authError = $state<string | null>(null);
  let initialized = $state(false);

  const canMutate = $derived(Boolean(adminEnvKey.trim()) || sessionRole === "super_admin");

  $effect(() => {
    void loadAccess();
  });

  async function loadAccess() {
    authError = null;
    if (!adminEnvKey.trim()) {
      const me = await authFetch<{ authenticated: boolean; user?: AuthUserPublic; csrf_token?: string }>(
        "/api/v1/auth/me"
      );
      if (me.ok && me.data?.authenticated && me.data.user) {
        sessionRole = me.data.user.role;
        setCsrfToken(me.data.csrf_token);
      } else {
        sessionRole = null;
      }
    }
    const ov = await authFetch<AdminAuthOverview>("/api/v1/admin/auth/overview", {}, adminEnvKey);
    initialized = true;
    if (ov.ok && ov.data) {
      overview = ov.data;
    } else {
      overview = null;
      authError = ov.error;
    }
  }
</script>

<AppShell title="Konsol Admin Akses · Sistem Insight Nasional" activePath="/admin/akses" wide={true}>
  <main class="auth-page">
    <section class="auth-hero">
      <div>
        <span class="kicker">Tata Kelola Keamanan &amp; Operasional Hub</span>
        <h1>Konsol Admin Pengguna &amp; API Key</h1>
        <p>
          Setujui atau tangguhkan akun, buka <em>lockout</em>, terbitkan kode pemulihan satu kali, atur kuota &amp; IP allowlist kunci, tangani tiket insiden, dan periksa audit log imutabel.
        </p>
      </div>
      <div class="auth-btn-row">
        <a href="/akun" class="auth-btn">Portal Akun</a>
      </div>
    </section>

    {#if !overview && initialized}
      <section class="auth-panel">
        <h2>Autentikasi Administrator Diperlukan</h2>
        <p class="auth-muted">
          Masuk sebagai <code>super_admin</code>/<code>operator</code> melalui <a href="/akun">Portal Akun</a>, atau tempel kunci administrator <code>SIN_API_KEY</code> di bawah untuk sesi konsol ini (tidak disimpan di browser).
        </p>
        {#if authError}<div class="auth-alert is-err"><ShieldAlert size={16} /><span>{authError}</span></div>{/if}
        <div class="auth-btn-row">
          <input
            type="password"
            bind:value={adminEnvKey}
            placeholder="Tempel SIN_API_KEY..."
            autocomplete="off"
            style="min-height:44px; min-width:260px; padding:0.45rem 0.7rem; border:1px solid var(--border-control); border-radius:6px; background:var(--bg-page); color:var(--ink-primary)"
          />
          <button type="button" class="auth-btn is-primary" onclick={loadAccess}>Buka Konsol</button>
        </div>
      </section>
    {:else if overview}
      <section class="auth-kpi-grid" aria-label="Ringkasan Statistik Keamanan">
        <div class="auth-kpi"><div class="auth-kpi-label">Pengguna Aktif / Total</div><div class="auth-kpi-val">{overview.active_users}/{overview.total_users}</div></div>
        <div class="auth-kpi"><div class="auth-kpi-label">Menunggu / Ditangguhkan</div><div class="auth-kpi-val">{overview.pending_users}/{overview.suspended_users}</div></div>
        <div class="auth-kpi"><div class="auth-kpi-label">Sesi Aktif</div><div class="auth-kpi-val">{overview.active_sessions}</div></div>
        <div class="auth-kpi"><div class="auth-kpi-label">Kunci Aktif / Rotating</div><div class="auth-kpi-val">{overview.active_keys}/{overview.rotating_keys}</div></div>
        <div class="auth-kpi"><div class="auth-kpi-label">Tiket Terbuka</div><div class="auth-kpi-val">{overview.open_incidents}</div></div>
        <div class="auth-kpi"><div class="auth-kpi-label">Audit 24 Jam</div><div class="auth-kpi-val">{overview.audit_events_24h}</div></div>
      </section>

      <div class="auth-tabs" role="tablist">
        <button type="button" class="auth-tab" class:is-active={tab === "users"} onclick={() => (tab = "users")}>
          <Users size={15} /><span>Pengguna</span>
        </button>
        <button type="button" class="auth-tab" class:is-active={tab === "keys"} onclick={() => (tab = "keys")}>
          <KeyRound size={15} /><span>API Key</span>
        </button>
        <button type="button" class="auth-tab" class:is-active={tab === "incidents"} onclick={() => (tab = "incidents")}>
          <LifeBuoy size={15} /><span>Tiket Insiden ({overview.open_incidents})</span>
        </button>
        <button type="button" class="auth-tab" class:is-active={tab === "audit"} onclick={() => (tab = "audit")}>
          <History size={15} /><span>Audit Log</span>
        </button>
      </div>

      {#if tab === "users"}
        <AdminUsersPanel {adminEnvKey} {canMutate} onChanged={loadAccess} />
      {:else if tab === "keys"}
        <AdminKeysPanel {adminEnvKey} {canMutate} onChanged={loadAccess} />
      {:else if tab === "incidents"}
        <AdminIncidentsPanel {adminEnvKey} {canMutate} onChanged={loadAccess} />
      {:else}
        <AdminAuditLogPanel {adminEnvKey} />
      {/if}
    {/if}
  </main>
</AppShell>
