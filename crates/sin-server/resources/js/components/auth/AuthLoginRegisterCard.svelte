<script lang="ts">
  import KeyRound from "lucide-svelte/icons/key-round";
  import LogIn from "lucide-svelte/icons/log-in";
  import ShieldAlert from "lucide-svelte/icons/shield-alert";
  import ShieldCheck from "lucide-svelte/icons/shield-check";
  import UserPlus from "lucide-svelte/icons/user-plus";
  import { authFetch } from "@/lib/auth-api";
  import type { AuthUserPublic } from "@/lib/auth-types";

  interface Props {
    initialTab?: "login" | "register" | "reset";
    registrationMode?: string;
    onAuthenticated: (user: AuthUserPublic, csrf: string) => void;
  }

  let { initialTab = "login", registrationMode = "open", onAuthenticated }: Props = $props();

  let tab = $state<"login" | "register" | "reset">("login");
  $effect(() => {
    tab = initialTab;
  });

  let email = $state("");
  let password = $state("");
  let fullName = $state("");
  let organization = $state("");
  let websiteHp = $state("");
  let resetToken = $state("");
  let newPassword = $state("");

  let busy = $state(false);
  let errorMsg = $state<string | null>(null);
  let okMsg = $state<string | null>(null);

  async function onLogin(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<{ authenticated: boolean; user: AuthUserPublic; csrf_token: string }>(
      "/api/v1/auth/login",
      { method: "POST", body: JSON.stringify({ email, password }) }
    );
    busy = false;
    if (!res.ok || !res.data?.user) {
      errorMsg = res.error ?? "Gagal masuk.";
      return;
    }
    onAuthenticated(res.data.user, res.data.csrf_token);
  }

  async function onRegister(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<{
      authenticated: boolean;
      user?: AuthUserPublic;
      csrf_token?: string;
      message?: string;
    }>("/api/v1/auth/register", {
      method: "POST",
      body: JSON.stringify({
        email,
        full_name: fullName,
        organization,
        password,
        website: websiteHp || null,
      }),
    });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Pendaftaran gagal.";
      return;
    }
    if (res.data?.authenticated && res.data.user && res.data.csrf_token) {
      onAuthenticated(res.data.user, res.data.csrf_token);
    } else {
      okMsg = res.data?.message ?? "Pendaftaran diterima; menunggu persetujuan administrator.";
    }
  }

  async function onRequestReset(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<{ message?: string }>("/api/v1/auth/password-reset/request", {
      method: "POST",
      body: JSON.stringify({ email }),
    });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal mengirim permintaan pemulihan.";
      return;
    }
    okMsg = res.data?.message ?? "Permintaan kode pemulihan dicatat.";
  }

  async function onConfirmReset(ev: SubmitEvent) {
    ev.preventDefault();
    busy = true;
    errorMsg = null;
    okMsg = null;
    const res = await authFetch<{ message?: string }>("/api/v1/auth/password-reset/confirm", {
      method: "POST",
      body: JSON.stringify({ token: resetToken, new_password: newPassword }),
    });
    busy = false;
    if (!res.ok) {
      errorMsg = res.error ?? "Gagal mereset kata sandi.";
      return;
    }
    okMsg = res.data?.message ?? "Kata sandi berhasil diperbarui. Silakan masuk.";
    resetToken = "";
    newPassword = "";
    tab = "login";
  }
</script>

<section class="auth-panel" aria-label="Masuk atau Daftar Akun">
  <div class="auth-tabs" role="tablist">
    <button type="button" class="auth-tab" class:is-active={tab === "login"} onclick={() => (tab = "login")}>
      <LogIn size={15} /><span>Masuk</span>
    </button>
    <button type="button" class="auth-tab" class:is-active={tab === "register"} onclick={() => (tab = "register")}>
      <UserPlus size={15} /><span>Daftar Akun</span>
    </button>
    <button type="button" class="auth-tab" class:is-active={tab === "reset"} onclick={() => (tab = "reset")}>
      <KeyRound size={15} /><span>Lupa Sandi</span>
    </button>
  </div>

  {#if errorMsg}
    <div class="auth-alert is-err" role="alert"><ShieldAlert size={16} /><span>{errorMsg}</span></div>
  {/if}
  {#if okMsg}
    <div class="auth-alert is-ok" role="status"><ShieldCheck size={16} /><span>{okMsg}</span></div>
  {/if}

  {#if tab === "login"}
    <form onsubmit={onLogin}>
      <h2>Masuk ke Portal Pengembang</h2>
      <p class="auth-muted">
        Kelola banyak API key v2 ber-checksum CRC32, rotasi tanpa <em>downtime</em>, allowlist IP, sesi aktif, dan tiket insiden.
      </p>
      <div class="auth-form-grid">
        <label class="auth-field">
          <span>Email</span>
          <input type="email" required bind:value={email} autocomplete="email" placeholder="nama@instansi.go.id" />
        </label>
        <label class="auth-field">
          <span>Kata Sandi</span>
          <input type="password" required bind:value={password} autocomplete="current-password" />
        </label>
      </div>
      <div class="auth-btn-row" style="margin-top:0.9rem">
        <button type="submit" class="auth-btn is-primary" disabled={busy}>
          <LogIn size={15} /><span>{busy ? "Memeriksa..." : "Masuk Sekarang"}</span>
        </button>
      </div>
    </form>
  {:else if tab === "register"}
    <form onsubmit={onRegister}>
      <h2>Daftar Akun Baru</h2>
      <p class="auth-muted">
        Standar sandi NIST SP 800-63B: minimal <strong>10 karakter</strong>, boleh spasi &amp; frasa unik, disimpan dengan hash <strong>Argon2id</strong>.
        {#if registrationMode === "approval_required"}
          Mode saat ini memerlukan persetujuan administrator sebelum akun aktif.
        {/if}
      </p>
      <div class="auth-form-grid">
        <label class="auth-field">
          <span>Nama Lengkap *</span>
          <input type="text" required minlength="2" maxlength="100" bind:value={fullName} placeholder="Nama atau peran tim" />
        </label>
        <label class="auth-field">
          <span>Instansi / Organisasi *</span>
          <input type="text" required minlength="2" maxlength="120" bind:value={organization} placeholder="OPD / Kampus / Media / Riset" />
        </label>
        <label class="auth-field">
          <span>Email *</span>
          <input type="email" required maxlength="120" bind:value={email} autocomplete="email" placeholder="tim@instansi.go.id" />
        </label>
        <label class="auth-field">
          <span>Kata Sandi (min. 10 karakter) *</span>
          <input type="password" required minlength="10" maxlength="128" bind:value={password} autocomplete="new-password" />
        </label>
        <input class="auth-honeypot" type="text" tabindex="-1" autocomplete="off" bind:value={websiteHp} aria-hidden="true" />
      </div>
      <div class="auth-btn-row" style="margin-top:0.9rem">
        <button type="submit" class="auth-btn is-primary" disabled={busy}>
          <UserPlus size={15} /><span>{busy ? "Mendaftarkan..." : "Buat Akun"}</span>
        </button>
      </div>
    </form>
  {:else}
    <div class="auth-grid">
      <form onsubmit={onRequestReset}>
        <h2>1. Minta Kode Pemulihan</h2>
        <p class="auth-muted">
          Tidak memerlukan email otomatis: sistem mencatat tiket pemulihan agar administrator dapat menyerahkan kode satu kali (berlaku 30 menit).
        </p>
        <label class="auth-field">
          <span>Email Terdaftar</span>
          <input type="email" required bind:value={email} placeholder="nama@instansi.go.id" />
        </label>
        <div class="auth-btn-row" style="margin-top:0.75rem">
          <button type="submit" class="auth-btn" disabled={busy}>Ajukan Kode Pemulihan</button>
        </div>
      </form>
      <form onsubmit={onConfirmReset}>
        <h2>2. Atur Ulang Kata Sandi</h2>
        <p class="auth-muted">Masukkan kode <code>sinrec_...</code> dari administrator dan kata sandi baru minimal 10 karakter.</p>
        <div class="auth-form-grid">
          <label class="auth-field auth-span">
            <span>Kode Pemulihan</span>
            <input type="text" required bind:value={resetToken} placeholder="sinrec_..." autocomplete="off" />
          </label>
          <label class="auth-field auth-span">
            <span>Kata Sandi Baru</span>
            <input type="password" required minlength="10" maxlength="128" bind:value={newPassword} autocomplete="new-password" />
          </label>
        </div>
        <div class="auth-btn-row" style="margin-top:0.75rem">
          <button type="submit" class="auth-btn is-primary" disabled={busy}>Simpan Sandi Baru</button>
        </div>
      </form>
    </div>
  {/if}
</section>
