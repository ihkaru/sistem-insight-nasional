import { page } from "@inertiajs/svelte";
import type { PortalTaxonomies } from "./types";

export const ROLE_STORAGE_KEY = "sin-active-role";
export const THEME_STORAGE_KEY = "sin-theme";

export function currentTaxonomy(): PortalTaxonomies | undefined {
  return (page.props as { taxonomy?: PortalTaxonomies } | undefined)?.taxonomy;
}

export function roleLabel(roleId: string): string {
  const labels = currentTaxonomy()?.role_labels;
  return (labels && labels[roleId]) || (roleId === "semua" ? "Gambaran Besar Keseluruhan" : roleId);
}

export function normalizeRole(raw: string | null | undefined): string {
  const key = (raw ?? "").trim().toLowerCase();
  if (!key) return "";
  const labels = currentTaxonomy()?.role_labels;
  if (labels) {
    return Object.prototype.hasOwnProperty.call(labels, key) ? key : "";
  }
  return /^[a-z0-9_-]+$/.test(key) ? key : "";
}

export function loadSavedRole(): string {
  try {
    return normalizeRole(localStorage.getItem(ROLE_STORAGE_KEY));
  } catch {
    return "";
  }
}

export function persistRole(role: string, updateUrl = true): void {
  const clean = normalizeRole(role);
  try {
    if (clean) localStorage.setItem(ROLE_STORAGE_KEY, clean);
    else localStorage.removeItem(ROLE_STORAGE_KEY);
  } catch {
    // Ignore restricted storage mode
  }
  if (updateUrl && typeof window !== "undefined") {
    const url = new URL(window.location.href);
    if (clean) url.searchParams.set("peran", clean);
    else url.searchParams.delete("peran");
    window.history.replaceState(null, "", url.pathname + url.search);
  }
}

export function withRoleHref(basePath: string, role: string): string {
  const clean = normalizeRole(role);
  if (!clean || clean === "semua") return basePath;
  return `${basePath}?peran=${encodeURIComponent(clean)}`;
}

export async function copyShareUrl(url: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(url);
    return true;
  } catch {
    window.prompt("Salin tautan ini untuk dibagikan:", url);
    return false;
  }
}

export function toggleColorTheme(): "light" | "dark" {
  const root = document.documentElement;
  const next = root.getAttribute("data-theme") === "dark" ? "light" : "dark";
  root.setAttribute("data-theme", next);
  try {
    localStorage.setItem(THEME_STORAGE_KEY, next);
  } catch {
    // Ignore storage failures
  }
  return next;
}
