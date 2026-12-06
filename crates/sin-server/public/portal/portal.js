(function () {
  "use strict";

  const ROLE_STORAGE_KEY = "sin-active-role";
  const ROLE_LABELS = {
    pimpinan: "Pimpinan Daerah & Bapperida",
    walidata: "Walidata Diskominfo",
    opd: "OPD Produsen Data",
    tpid: "TPID & Pengendalian Harga",
    desa: "Pemerintah Desa / Desa Cantik",
    bps: "Tim Pembina & Pakar BPS",
    semua: "Gambaran Besar Keseluruhan",
  };

  function validRole(r) {
    return Object.prototype.hasOwnProperty.call(ROLE_LABELS, r) ? r : "";
  }

  function syncNavRoleLinks(role) {
    document.querySelectorAll("[data-role-carry-link]").forEach((a) => {
      const basePath = a.getAttribute("href").split("?")[0];
      if (role && role !== "semua") {
        a.setAttribute("href", basePath + "?peran=" + encodeURIComponent(role));
      } else {
        a.setAttribute("href", basePath);
      }
    });
  }

  // 1. Light / Dark Theme Toggle
  const root = document.documentElement;
  const savedTheme = localStorage.getItem("sin-theme");
  if (savedTheme === "dark" || savedTheme === "light") {
    root.setAttribute("data-theme", savedTheme);
  }
  document.querySelectorAll("[data-theme-toggle]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = root.getAttribute("data-theme") === "dark" ? "light" : "dark";
      root.setAttribute("data-theme", next);
      localStorage.setItem("sin-theme", next);
    });
  });

  // 2. Copy Share Link Button (WhatsApp friendly)
  async function copyUrlWithFeedback(btn, targetUrl) {
    try {
      await navigator.clipboard.writeText(targetUrl);
      const orig = btn.textContent;
      btn.textContent = "Tautan Tersalin";
      setTimeout(() => { btn.textContent = orig; }, 1800);
    } catch {
      window.prompt("Salin tautan ini untuk dibagikan:", targetUrl);
    }
  }
  document.querySelectorAll("[data-copy-url]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const targetUrl = btn.getAttribute("data-copy-url") || window.location.href;
      copyUrlWithFeedback(btn, targetUrl);
    });
  });

  // 3. Role-First Landing Page Controller (Zero Cognitive Overload)
  const homeRoot = document.querySelector("[data-home-root]");
  if (homeRoot) {
    const gateway = homeRoot.querySelector("[data-role-gateway]");
    const roleBar = homeRoot.querySelector("[data-role-bar]");
    const roleWorkspace = homeRoot.querySelector("[data-role-workspace]");
    const overviewWorkspace = homeRoot.querySelector("[data-overview-workspace]");
    const activeRoleNameEl = homeRoot.querySelector("[data-active-role-name]");
    const overviewSwitchBtn = homeRoot.querySelector("[data-overview-switch]");
    const briefCountEl = homeRoot.querySelector("[data-role-brief-count]");
    const chartsWrap = homeRoot.querySelector("[data-role-charts-wrap]");
    const deadlinesWrap = homeRoot.querySelector("[data-role-deadlines-wrap]");

    let currentRole = validRole(homeRoot.getAttribute("data-initial-role") || "");

    function applyHomeRole(role, persist) {
      currentRole = validRole(role);
      if (persist) {
        if (currentRole) {
          localStorage.setItem(ROLE_STORAGE_KEY, currentRole);
          const url = new URL(window.location.href);
          url.searchParams.set("peran", currentRole);
          history.replaceState(null, "", url.pathname + url.search);
        } else {
          localStorage.removeItem(ROLE_STORAGE_KEY);
          history.replaceState(null, "", window.location.pathname);
        }
      }
      syncNavRoleLinks(currentRole);

      if (!currentRole) {
        gateway?.classList.remove("is-hidden");
        roleBar?.classList.add("is-hidden");
        roleWorkspace?.classList.add("is-hidden");
        overviewWorkspace?.classList.add("is-hidden");
        return;
      }

      gateway?.classList.add("is-hidden");
      roleBar?.classList.remove("is-hidden");
      if (activeRoleNameEl) {
        activeRoleNameEl.textContent = ROLE_LABELS[currentRole] || currentRole;
      }
      if (overviewSwitchBtn) {
        overviewSwitchBtn.classList.toggle("is-hidden", currentRole === "semua");
      }
      homeRoot.querySelectorAll("[data-role-calendar-link]").forEach((a) => {
        a.setAttribute(
          "href",
          currentRole === "semua" ? "/kalender" : "/kalender?peran=" + encodeURIComponent(currentRole)
        );
      });

      if (currentRole === "semua") {
        roleWorkspace?.classList.add("is-hidden");
        overviewWorkspace?.classList.remove("is-hidden");
        return;
      }

      overviewWorkspace?.classList.add("is-hidden");
      roleWorkspace?.classList.remove("is-hidden");

      // Show only matching role banner
      roleWorkspace.querySelectorAll("[data-role-banner]").forEach((b) => {
        b.classList.toggle("is-hidden", b.getAttribute("data-role-banner") !== currentRole);
      });

      // Show only matching role SVG charts
      let visibleCharts = 0;
      roleWorkspace.querySelectorAll("[data-role-charts-wrap] [data-item-roles]").forEach((fig) => {
        const roles = (fig.getAttribute("data-item-roles") || "").split(",");
        const match = roles.includes(currentRole);
        fig.classList.toggle("is-hidden", !match);
        if (match) visibleCharts += 1;
      });
      chartsWrap?.classList.toggle("is-hidden", visibleCharts === 0);

      // Show only matching role brief cards
      let visibleCards = 0;
      roleWorkspace.querySelectorAll("[data-role-card-grid] [data-item-roles]").forEach((card) => {
        const roles = (card.getAttribute("data-item-roles") || "").split(",");
        const match = roles.includes(currentRole);
        card.classList.toggle("is-hidden", !match);
        if (match) visibleCards += 1;
      });
      if (briefCountEl) {
        briefCountEl.textContent =
          visibleCards + " bahan paling relevan untuk " + ROLE_LABELS[currentRole];
      }

      // Show up to 3 nearest upcoming deadlines for this role
      let visibleDeadlines = 0;
      roleWorkspace.querySelectorAll("[data-role-deadline-grid] [data-item-roles]").forEach((ev) => {
        const roles = (ev.getAttribute("data-item-roles") || "").split(",");
        const match = roles.includes(currentRole) && visibleDeadlines < 3;
        ev.classList.toggle("is-hidden", !match);
        if (match) visibleDeadlines += 1;
      });
      deadlinesWrap?.classList.toggle("is-hidden", visibleDeadlines === 0);
    }

    homeRoot.querySelectorAll("[data-select-role]").forEach((btn) => {
      btn.addEventListener("click", () => {
        applyHomeRole(btn.getAttribute("data-select-role") || "", true);
        window.scrollTo({ top: 0, behavior: "smooth" });
      });
    });

    homeRoot.querySelectorAll("[data-open-role-gateway]").forEach((btn) => {
      btn.addEventListener("click", () => {
        applyHomeRole("", true);
        window.scrollTo({ top: 0, behavior: "smooth" });
      });
    });

    homeRoot.querySelectorAll("[data-copy-role-url]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const url = new URL(window.location.origin + "/");
        if (currentRole) url.searchParams.set("peran", currentRole);
        copyUrlWithFeedback(btn, url.toString());
      });
    });

    // Initial state: explicit URL ?peran= wins; else restore saved role if previously picked; else show clean Role Gateway
    if (!currentRole) {
      const saved = validRole(localStorage.getItem(ROLE_STORAGE_KEY) || "");
      if (saved) currentRole = saved;
    }
    applyHomeRole(currentRole, false);
  } else {
    // Non-home pages still carry saved role on nav links
    syncNavRoleLinks(validRole(localStorage.getItem(ROLE_STORAGE_KEY) || ""));
  }

  // 4. Filterable Role-Aware Calendar Controller (/kalender)
  const calRoot = document.querySelector("[data-calendar-root]");
  if (calRoot) {
    const roleBtns = Array.from(calRoot.querySelectorAll("[data-cal-role]"));
    const winSelect = calRoot.querySelector("[data-cal-window]");
    const catSelect = calRoot.querySelector("[data-cal-category]");
    const searchInput = calRoot.querySelector("[data-cal-search]");
    const confirmCheckbox = calRoot.querySelector("[data-cal-needs-confirm]");
    const items = Array.from(calRoot.querySelectorAll("[data-cal-item]"));
    const countEl = calRoot.querySelector("[data-cal-visible-count]");
    const activeLabelEl = calRoot.querySelector("[data-cal-active-label]");
    const emptyEl = calRoot.querySelector("[data-cal-empty]");

    let calRole = validRole(calRoot.getAttribute("data-initial-role") || "") || "semua";

    function filterCalendar() {
      const win = winSelect ? winSelect.value : "all";
      const cat = catSelect ? catSelect.value : "all";
      const q = (searchInput ? searchInput.value : "").trim().toLowerCase();
      const onlyConfirm = Boolean(confirmCheckbox && confirmCheckbox.checked);

      let visible = 0;
      items.forEach((el) => {
        const roles = (el.getAttribute("data-roles") || "").split(",");
        const matchRole = calRole === "semua" || roles.includes(calRole);
        const matchWin = win === "all" || el.getAttribute("data-window") === win;
        const matchCat = cat === "all" || el.getAttribute("data-category") === cat;
        const matchConf = !onlyConfirm || el.getAttribute("data-needs-confirm") === "true";
        const matchQ = !q || (el.getAttribute("data-search") || "").includes(q);
        const show = matchRole && matchWin && matchCat && matchConf && matchQ;
        el.classList.toggle("is-hidden", !show);
        if (show) visible += 1;
      });

      if (countEl) countEl.textContent = String(visible);
      if (activeLabelEl) activeLabelEl.textContent = ROLE_LABELS[calRole] || "Semua Peran";
      emptyEl?.classList.toggle("is-hidden", visible > 0);
      roleBtns.forEach((b) => {
        b.setAttribute("aria-pressed", b.getAttribute("data-cal-role") === calRole ? "true" : "false");
      });
    }

    roleBtns.forEach((b) => {
      b.addEventListener("click", () => {
        calRole = b.getAttribute("data-cal-role") || "semua";
        const url = new URL(window.location.href);
        if (calRole === "semua") url.searchParams.delete("peran");
        else url.searchParams.set("peran", calRole);
        history.replaceState(null, "", url.pathname + url.search);
        filterCalendar();
      });
    });
    winSelect?.addEventListener("change", filterCalendar);
    catSelect?.addEventListener("change", filterCalendar);
    searchInput?.addEventListener("input", filterCalendar);
    confirmCheckbox?.addEventListener("change", filterCalendar);

    calRoot.querySelector("[data-copy-cal-url]")?.addEventListener("click", (ev) => {
      copyUrlWithFeedback(ev.currentTarget, window.location.href);
    });

    const calCommentBox = calRoot.querySelector("[data-cal-comment]");
    calRoot.querySelectorAll("[data-prefill-cal-confirm]").forEach((btn) => {
      btn.addEventListener("click", () => {
        if (calCommentBox) {
          calCommentBox.value = btn.getAttribute("data-prefill-cal-confirm") || "";
          calCommentBox.focus();
          calCommentBox.scrollIntoView({ behavior: "smooth", block: "center" });
        }
      });
    });

    filterCalendar();
  }

  // 5. Team Control Room Roadmap Controller (/peta-jalan)
  const rmRoot = document.querySelector("[data-roadmap-root]");
  if (rmRoot) {
    const execBtns = Array.from(rmRoot.querySelectorAll("[data-rm-exec]"));
    const tierSelect = rmRoot.querySelector("[data-rm-tier]");
    const roleSelect = rmRoot.querySelector("[data-rm-role]");
    const searchInput = rmRoot.querySelector("[data-rm-search]");
    const readyCheckbox = rmRoot.querySelector("[data-rm-ready-only]");
    const items = Array.from(rmRoot.querySelectorAll("[data-rm-item]"));
    const countEl = rmRoot.querySelector("[data-rm-visible-count]");
    const emptyEl = rmRoot.querySelector("[data-rm-empty]");

    let execFilter = "todo_all";

    function filterRoadmap() {
      const tier = tierSelect ? tierSelect.value : "all";
      const role = roleSelect ? roleSelect.value : "semua";
      const q = (searchInput ? searchInput.value : "").trim().toLowerCase();
      const onlyReady = Boolean(readyCheckbox && readyCheckbox.checked);

      let visible = 0;
      items.forEach((el) => {
        const status = el.getAttribute("data-status") || "";
        const exec = el.getAttribute("data-exec") || "";
        const roles = (el.getAttribute("data-roles") || "").split(",");
        let matchExec = true;
        if (execFilter === "todo_all") matchExec = status !== "done";
        else if (execFilter === "done") matchExec = status === "done";
        else matchExec = status !== "done" && exec === execFilter;

        const matchTier = tier === "all" || el.getAttribute("data-tier") === tier;
        const matchRole = role === "semua" || roles.includes(role);
        const matchReady = !onlyReady || el.getAttribute("data-ready") === "true";
        const matchQ = !q || (el.getAttribute("data-search") || "").includes(q);

        const show = matchExec && matchTier && matchRole && matchReady && matchQ;
        el.classList.toggle("is-hidden", !show);
        if (show) visible += 1;
      });

      if (countEl) countEl.textContent = String(visible);
      emptyEl?.classList.toggle("is-hidden", visible > 0);
      execBtns.forEach((b) => {
        b.setAttribute("aria-pressed", b.getAttribute("data-rm-exec") === execFilter ? "true" : "false");
      });
    }

    execBtns.forEach((b) => {
      b.addEventListener("click", () => {
        execFilter = b.getAttribute("data-rm-exec") || "todo_all";
        filterRoadmap();
      });
    });
    tierSelect?.addEventListener("change", filterRoadmap);
    roleSelect?.addEventListener("change", filterRoadmap);
    searchInput?.addEventListener("input", filterRoadmap);
    readyCheckbox?.addEventListener("change", filterRoadmap);

    const rmCommentBox = rmRoot.querySelector("[data-rm-comment]");
    rmRoot.querySelectorAll("[data-prefill-rm-note]").forEach((btn) => {
      btn.addEventListener("click", () => {
        if (rmCommentBox) {
          rmCommentBox.value = btn.getAttribute("data-prefill-rm-note") || "";
          rmCommentBox.focus();
          rmCommentBox.scrollIntoView({ behavior: "smooth", block: "center" });
        }
      });
    });

    filterRoadmap();
  }

  // 6. Closed-Loop Human Confirmation & Free-Text Feedback Forms
  document.querySelectorAll("[data-feedback-form]").forEach((form) => {
    form.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      const statusBox = form.querySelector("[data-feedback-status]");
      const submitBtn = form.querySelector("button[type='submit']");
      const fd = new FormData(form);

      const payload = {
        article_slug: String(fd.get("article_slug") || ""),
        verdict: String(fd.get("verdict") || "layak_pakai"),
        reviewer_role: String(fd.get("reviewer_role") || "BPS Mempawah"),
        reviewer_org: String(fd.get("reviewer_org") || "").trim() || null,
        comment: String(fd.get("comment") || "").trim(),
        surface: String(fd.get("surface") || "article"),
        website_hp: String(fd.get("website_hp") || "").trim() || null,
      };

      if (payload.comment.length < 3) {
        statusBox.className = "feedback-status is-err";
        statusBox.textContent = "Mohon tuliskan masukan atau konfirmasi minimal 3 karakter.";
        return;
      }

      submitBtn.disabled = true;
      const prevLabel = submitBtn.textContent;
      submitBtn.textContent = "Menyimpan...";
      statusBox.className = "feedback-status";

      try {
        const resp = await fetch("/api/v1/public/feedback", {
          method: "POST",
          headers: { "Content-Type": "application/json", "Accept": "application/json" },
          body: JSON.stringify(payload),
        });
        const data = await resp.json().catch(() => ({}));
        if (!resp.ok) {
          statusBox.className = "feedback-status is-err";
          statusBox.textContent = data.message || "Gagal menyimpan masukan. Mohon periksa isian Anda.";
        } else {
          statusBox.className = "feedback-status is-ok";
          statusBox.textContent =
            "Terima kasih! Masukan Anda tersimpan (ID " +
            (data.feedback_id || "tercatat") +
            ") dan langsung diterima tim penyusun BPS Mempawah untuk ditindaklanjuti.";
          form.reset();
        }
      } catch {
        statusBox.className = "feedback-status is-err";
        statusBox.textContent = "Koneksi ke server terputus. Silakan coba kirim ulang.";
      } finally {
        submitBtn.disabled = false;
        submitBtn.textContent = prevLabel;
      }
    });
  });

  // 7. 1-Click Horizontal Swipe Deck Controller
  const deckRoot = document.querySelector("[data-deck-root]");
  if (deckRoot) {
    const slides = Array.from(deckRoot.querySelectorAll(".deck-slide"));
    const total = slides.length;
    const counterEl = document.querySelector("[data-deck-counter]");
    const progressEl = document.querySelector("[data-deck-progress]");
    const noteEl = document.querySelector("[data-deck-note-text]");
    const notesPanel = document.querySelector("[data-deck-notes]");
    const overviewEl = document.querySelector("[data-deck-overview]");
    const overviewTiles = Array.from(document.querySelectorAll("[data-overview-jump]"));

    let current = 0;
    const hashIdx = parseInt(window.location.hash.replace("#slide-", ""), 10);
    if (!Number.isNaN(hashIdx) && hashIdx >= 1 && hashIdx <= total) {
      current = hashIdx - 1;
    }

    function show(idx) {
      current = Math.max(0, Math.min(total - 1, idx));
      slides.forEach((s, i) => s.classList.toggle("is-active", i === current));
      overviewTiles.forEach((t, i) => t.classList.toggle("is-current", i === current));
      if (counterEl) {
        counterEl.textContent =
          String(current + 1).padStart(2, "0") + " / " + String(total).padStart(2, "0");
      }
      if (progressEl) {
        progressEl.style.width = (((current + 1) / total) * 100).toFixed(1) + "%";
      }
      if (noteEl && slides[current]) {
        noteEl.textContent = slides[current].getAttribute("data-speaker-note") || "";
      }
      history.replaceState(null, "", "#slide-" + (current + 1));
    }

    document.querySelector("[data-deck-prev]")?.addEventListener("click", () => show(current - 1));
    document.querySelector("[data-deck-next]")?.addEventListener("click", () => show(current + 1));
    document.querySelector("[data-deck-notes-toggle]")?.addEventListener("click", () => {
      notesPanel?.classList.toggle("is-open");
    });
    document.querySelector("[data-deck-overview-toggle]")?.addEventListener("click", () => {
      overviewEl?.classList.toggle("is-open");
    });
    document.querySelector("[data-deck-overview-close]")?.addEventListener("click", () => {
      overviewEl?.classList.remove("is-open");
    });
    document.querySelector("[data-deck-fullscreen]")?.addEventListener("click", () => {
      if (!document.fullscreenElement) {
        document.documentElement.requestFullscreen?.().catch(() => {});
      } else {
        document.exitFullscreen?.().catch(() => {});
      }
    });
    overviewTiles.forEach((tile) => {
      tile.addEventListener("click", () => {
        const idx = parseInt(tile.getAttribute("data-overview-jump") || "0", 10);
        overviewEl?.classList.remove("is-open");
        show(idx);
      });
    });

    window.addEventListener("keydown", (ev) => {
      const tag = (ev.target && ev.target.tagName || "").toLowerCase();
      if (tag === "input" || tag === "textarea" || tag === "select") return;
      if (ev.key === "ArrowRight" || ev.key === "PageDown" || ev.key === " ") {
        ev.preventDefault();
        show(current + 1);
      } else if (ev.key === "ArrowLeft" || ev.key === "PageUp") {
        ev.preventDefault();
        show(current - 1);
      } else if (ev.key === "Escape") {
        overviewEl?.classList.toggle("is-open");
      } else if (ev.key.toLowerCase() === "p") {
        notesPanel?.classList.toggle("is-open");
      } else if (ev.key.toLowerCase() === "f") {
        if (!document.fullscreenElement) {
          document.documentElement.requestFullscreen?.().catch(() => {});
        } else {
          document.exitFullscreen?.().catch(() => {});
        }
      }
    });

    let touchX = 0;
    let touchY = 0;
    deckRoot.addEventListener("touchstart", (ev) => {
      if (ev.touches.length === 1) {
        touchX = ev.touches[0].clientX;
        touchY = ev.touches[0].clientY;
      }
    }, { passive: true });
    deckRoot.addEventListener("touchend", (ev) => {
      if (ev.changedTouches.length !== 1) return;
      const dx = ev.changedTouches[0].clientX - touchX;
      const dy = ev.changedTouches[0].clientY - touchY;
      if (Math.abs(dx) > 55 && Math.abs(dx) > Math.abs(dy) * 1.4) {
        if (dx < 0) show(current + 1);
        else show(current - 1);
      }
    }, { passive: true });

    show(current);
  }
})();
