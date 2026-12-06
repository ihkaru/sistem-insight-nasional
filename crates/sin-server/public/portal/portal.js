(function () {
  "use strict";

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
  document.querySelectorAll("[data-copy-url]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const targetUrl = btn.getAttribute("data-copy-url") || window.location.href;
      try {
        await navigator.clipboard.writeText(targetUrl);
        const orig = btn.textContent;
        btn.textContent = "Tautan Tersalin";
        setTimeout(() => { btn.textContent = orig; }, 1800);
      } catch {
        window.prompt("Salin tautan ini untuk dibagikan:", targetUrl);
      }
    });
  });

  // 3. Wave Filter Chips on Landing Page
  const chips = document.querySelectorAll("[data-wave-filter]");
  const sections = document.querySelectorAll("[data-wave-section]");
  chips.forEach((chip) => {
    chip.addEventListener("click", () => {
      const chosen = chip.getAttribute("data-wave-filter");
      chips.forEach((c) => c.setAttribute("aria-pressed", c === chip ? "true" : "false"));
      sections.forEach((sec) => {
        const wave = sec.getAttribute("data-wave-section");
        sec.style.display = chosen === "all" || chosen === wave ? "" : "none";
      });
    });
  });

  // 4. Closed-Loop Human Confirmation & Free-Text Feedback Forms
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
            "Terima kasih! Masukan tersimpan dengan ID " +
            (data.feedback_id || "tercatat") +
            " dan langsung tersedia untuk ditindaklanjuti melalui CLI `sin feedback list`.";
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

  // 5. 1-Click Horizontal Swipe Deck Controller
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

    // Keyboard navigation (disabled while typing inside feedback form inputs)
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

    // Touch swipe on mobile/tablet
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
