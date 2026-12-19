<script lang="ts">
  import KeyRound from "lucide-svelte/icons/key-round";
  import Laptop from "lucide-svelte/icons/laptop";
  import LifeBuoy from "lucide-svelte/icons/life-buoy";
  import LogOut from "lucide-svelte/icons/log-out";
  import Search from "lucide-svelte/icons/search";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import AppShell from "@/components/layout/AppShell.svelte";
  import Badge from "@/components/ui/Badge.svelte";
  import AuthLoginRegisterCard from "@/components/auth/AuthLoginRegisterCard.svelte";
  import DeveloperKeysPanel from "@/components/auth/DeveloperKeysPanel.svelte";
  import SessionsSecurityPanel from "@/components/auth/SessionsSecurityPanel.svelte";
  import KeyDiagnosticsPanel from "@/components/auth/KeyDiagnosticsPanel.svelte";
  import IncidentSupportPanel from "@/components/auth/IncidentSupportPanel.svelte";
  import { authFetch, setCsrfToken } from "@/lib/auth-api";
  import type { AuthUserPublic } from "@/lib/auth-types";

  interface Props {
    initial_tab?: string;
    allowed_scopes: string[];
    registration_mode?: string;
  }

  let { initial_tab = "login", allowed_scopes, registration_mode = "open" }: Props = $props();

  let user = $state<AuthUserPublic | null>(null);
  let checking = $state(true);
  let activeTab = $state<"keys" | "sessions" | "diagnose" | "incidents">("keys");

  const resolvedInitialTab = $derived(
    initial_tab === "register" ? "register" : initial_tab === "reset" ? "reset" : "login"
  );

  $effect(() => {
    void checkSession();
  });

  async function checkSession() {
    checking = true;
    const res = await authFetch<{
      authenticated: boolean;
      user?: AuthUserPublic;
      csrf_token?: string;
    }>("/api/v1/auth/me");
    checking = false;
    if (res.ok && res.data?.authenticated && res.data.user) {
      user = res.data.user;
      setCsrfToken(res.data.csrf_token);
    } else {
      user = null;
    }
  }

  function handleAuthenticated(u: AuthUserPublic, csrf: string) {
    user = u;
    setCsrfToken(csrf);
    activeTab = "keys";
  }

  async function onLogout() {
    await authFetch("/api/v1/auth/logout", { method: "POST" });
    user = null;
    setCsrfToken("");
  }
</script>

<AppShell title="Akun & API Key · Sistem Insight Nasional" activePath="/akun" wide={true}>
  <main class="auth-page">
    <section class="auth-hero">
      <div>
        <span class="kicker">Portal Pengembang · OWASP API Top 10 + NIST SP 800-63B</span>
        <h1>Akun Pengembang &amp; Siklus API Key v2</h1>
        <p>
          Daftar akun aman ber-hash Argon2id, terbitkan API key ber-checksum CRC32 dengan cakupan baca granular, rotasi tanpa <em>downtime</em>, periksa masalah kunci, dan laporkan insiden langsung ke administrator.
        </p>
      </div>
      {#if user}
        <div class="auth-btn-row">
          <Badge tone="ok"><ShieldCheck size={13} /> <span>{user.role}</span></Badge>
          {#if user.role === "super_admin" || user.role === "operator"}
            <a href="/admin/akses" class="auth-btn">Konsol Admin</a>
          {/if}
          <button type="button" class="auth-btn" onclick={onLogout}>
            <LogOut size={14} /><span>Keluar</span>
          </button>
        </div>
      {/if}
    </section>

    {#if checking}
      <div class="auth-panel"><p class="auth-muted" style="margin:0">Memeriksa sesi masuk...</p></div>
    {:else if !user}
      <AuthLoginRegisterCard
        initialTab={resolvedInitialTab}
        registrationMode={registration_mode}
        onAuthenticated={handleAuthenticated}
      />
      <KeyDiagnosticsPanel />
      <IncidentSupportPanel authenticated={false} />
    {:else}
      <section class="auth-panel" style="padding:0.9rem 1.15rem">
        <div style="display:flex; justify-content:space-between; gap:0.75rem; flex-wrap:wrap; align-items:center">
          <div>
            <strong>{user.full_name}</strong> · <span class="auth-mono">{user.email}</span><br />
            <span class="auth-muted" style="margin:0">{user.organization} · Kuota maksimal {user.max_api_keys} kunci aktif</span>
          </div>
          <Badge tone={user.status === "active" ? "ok" : "warn"}>{user.status}</Badge>
        </div>
      </section>

      <div class="auth-tabs" role="tablist">
        <button type="button" class="auth-tab" class:is-active={activeTab === "keys"} onclick={() => (activeTab = "keys")}>
          <KeyRound size={15} /><span>API Key</span>
        </button>
        <button type="button" class="auth-tab" class:is-active={activeTab === "sessions"} onclick={() => (activeTab = "sessions")}>
          <Laptop size={15} /><span>Sesi &amp; Sandi</span>
        </button>
        <button type="button" class="auth-tab" class:is-active={activeTab === "diagnose"} onclick={() => (activeTab = "diagnose")}>
          <Search size={15} /><span>Diagnostik Kunci</span>
        </button>
        <button type="button" class="auth-tab" class:is-active={activeTab === "incidents"} onclick={() => (activeTab = "incidents")}>
          <LifeBuoy size={15} /><span>Insiden &amp; Banding</span>
        </button>
      </div>

      {#if activeTab === "keys"}
        <DeveloperKeysPanel
          allowedScopes={allowed_scopes}
          defaultOrg={user.organization}
          onPanicDone={() => { user = null; setCsrfToken(""); }}
        />
      {:else if activeTab === "sessions"}
        <SessionsSecurityPanel onLoggedOut={() => { user = null; setCsrfToken(""); }} />
      {:else if activeTab === "diagnose"}
        <KeyDiagnosticsPanel />
      {:else}
        <IncidentSupportPanel authenticated={true} defaultEmail={user.email} />
      {/if}
    {/if}
  </main>
</AppShell>
