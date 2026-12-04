"""Deterministic Markdown renderer for the deadline calendar. No clock, no network."""

from __future__ import annotations

import os
from datetime import date
from pathlib import Path

from .calendar_core import CALENDAR_MD_REL, occurrences, parse_rpjmd_targets

MONTHS = ["", "Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"]
DAYS_ID = {"Mon": "Senin", "Tue": "Selasa", "Wed": "Rabu", "Thu": "Kamis", "Fri": "Jumat", "Sat": "Sabtu", "Sun": "Minggu"}
BADGE = {
    "teks-diarsipkan": "teks diarsipkan",
    "dokumen-lokal": "dokumen lokal",
    "sumber-web-sekunder": "web sekunder",
    "hipotesis": "hipotesis",
}
HEADER = "<!-- DIHASILKAN OTOMATIS dari kalender-tenggat.json oleh calendar_build.py. Jangan edit tangan. -->"


def describe_rule(event: dict) -> str:
    kind = event["kind"]
    rule = event.get("rule", {})
    if kind == "pending":
        return "belum ada tanggal"
    if kind == "relative":
        return rule.get("description", "relatif")
    if kind in ("one-off", "target"):
        return event.get("date") or f"tahun {event['year']}"
    freq = rule["freq"]
    if freq == "yearly":
        month = MONTHS[rule["month"]]
        if "week" in rule:
            return f"tiap tahun, paling lambat minggu ke-{rule['week']} {month}"
        if rule.get("end_of_month"):
            return f"tiap tahun, paling lambat akhir {month}"
        return f"tiap tahun, paling lambat {rule['day']} {month}"
    if freq == "monthly":
        return f"tanggal {rule['day']} setiap bulan"
    if freq == "weekly":
        days = " atau ".join(DAYS_ID[d] for d in (rule.get("weekdays") or [rule["weekday"]]))
        extra = f" pukul {rule['time']} {rule.get('tz', '')}".rstrip() if "time" in rule else ""
        return f"setiap {days}{extra}"
    if freq == "daily":
        extra = f" pukul {rule['time']} {rule.get('tz', '')}".rstrip() if "time" in rule else ""
        return ("setiap hari kerja" if rule.get("working_days") else "setiap hari") + extra
    if freq == "min_per_year":
        return f"minimal {rule['count']} kali per tahun"
    return freq


def _link(root: Path, event: dict) -> str:
    ev = event.get("evidence")
    if ev:
        rel = os.path.relpath(root / ev["file"], (root / CALENDAR_MD_REL).parent).replace(os.sep, "/")
        return f"[{Path(ev['file']).name}]({rel})"
    if event.get("source_url"):
        return f"[sumber]({event['source_url']})"
    return "-"


def _owners(event: dict) -> str:
    return ", ".join(f"`{o}`" for o in event.get("owners", [])) or "-"


def _kind_label(event: dict) -> str:
    return {"recurring": "batas paling lambat", "one-off": "tanggal tetap", "target": "akhir tahun target"}.get(event["kind"], event["kind"])


def _dated_rows(events: list[dict], start: date, end: date) -> list[tuple[date, dict]]:
    rows: list[tuple[date, dict]] = []
    for e in events:
        if e["kind"] == "recurring" and e["rule"]["freq"] != "yearly":
            continue
        for d in occurrences(e, start, end):
            rows.append((d, e))
    return sorted(rows, key=lambda r: (r[0], r[1]["id"]))


def _table(root: Path, rows: list[tuple[date, dict]]) -> list[str]:
    out = ["| Tanggal | Jenis | Kegiatan | Pelaksana | Verifikasi | Bukti | Roadmap |", "|---|---|---|---|---|---|---|"]
    for d, e in rows:
        out.append(
            f"| `{d.isoformat()}` | {_kind_label(e)} | {e['title']} | {_owners(e)} | {BADGE[e['verification']]} | {_link(root, e)} | {', '.join(e.get('roadmap', [])) or '-'} |"
        )
    return out


def render_markdown(root: Path, data: dict) -> str:
    events = data["events"]
    as_of = date.fromisoformat(data["last_verified"])
    year_end = date(as_of.year, 12, 31)
    nxt = as_of.year + 1
    lines = [
        HEADER,
        "",
        "# Kalender Tenggat dan Tanggal Penting",
        "",
        f"Terakhir diverifikasi: `{data['last_verified']}` | Sumber kebenaran: [`kalender-tenggat.json`](kalender-tenggat.json) | Jumlah peristiwa: `{len(events)}`",
        "",
        "Tujuan: satu tempat untuk tenggat dan tanggal penting yang menentukan **kapan** Sistem Insight Nasional harus menyiapkan bahan (prinsip *Sekali Dayung*, `EA-09`). Peta kegiatan dan skornya ada di [`peta-kegiatan-rutin-tunggangan.md`](../03-kabupaten-kota/61.02-mempawah/kegiatan-rutin/peta-kegiatan-rutin-tunggangan.md).",
        "",
        "> [!IMPORTANT]",
        f"> {data['week_convention']} Tenggat berpola \"paling lambat\" adalah batas akhir, bukan jadwal lokal Mempawah (jadwal lokal: `PH-0019D`).",
        "",
        "**Tingkat verifikasi:**",
        "",
    ]
    lines += [f"- `{BADGE[k]}`: {v}" for k, v in data["verification_levels"].items()]
    lines += [
        "",
        "**Perintah:** `bun run calendar:build` (hasilkan ulang berkas ini), `bun run calendar:upcoming -- --today YYYY-MM-DD --days 45` (tenggat mendekat, bergantung tanggal yang Anda berikan).",
        "",
        f"## 1. Sisa Tahun {as_of.year} setelah `{data['last_verified']}`",
        "",
    ]
    lines += _table(root, _dated_rows(events, as_of, year_end))
    lines += ["", f"## 2. Tahun {nxt} (Urut Tanggal)", ""]
    lines += _table(root, _dated_rows(events, date(nxt, 1, 1), date(nxt, 12, 31)))

    lines += ["", "## 3. Rutinitas Berkala (Tanpa Tanggal Tunggal)", "", "| Kegiatan | Pola | Pelaksana | Verifikasi | Bukti | Catatan |", "|---|---|---|---|---|---|"]
    for e in events:
        if e["kind"] == "recurring" and e["rule"]["freq"] != "yearly":
            lines.append(f"| {e['title']} | {describe_rule(e)} | {_owners(e)} | {BADGE[e['verification']]} | {_link(root, e)} | {e.get('notes', '-')} |")

    lines += ["", f"## 4. Tonggak Lintas Tahun (Setelah {nxt})", ""]
    far = _dated_rows(events, date(nxt + 1, 1, 1), date(2100, 12, 31))
    lines += _table(root, far)

    rpjmd = parse_rpjmd_targets(root)
    lines += ["", "## 5. Target RPJMD per Indikator (Diturunkan Otomatis dari Tabel 3.3)", ""]
    if rpjmd:
        lines += ["| Indikator | 2027 | 2028 | 2029 | 2030 | Pengampu data |", "|---|---:|---:|---:|---:|---|"]
        for r in rpjmd:
            t = r["targets"]
            lines.append(f"| {r['indikator']} | {t.get('2027', '-')} | {t.get('2028', '-')} | {t.get('2029', '-')} | {t.get('2030', '-')} | {r['pengampu']} |")
    else:
        lines.append("Tabel RPJMD tidak ditemukan.")

    lines += ["", "## 6. Pola Rilis Statistik dan Horizon Hukum (Tanpa Tanggal Pasti)", "", "| Kegiatan | Pola | Verifikasi | Bukti | Catatan |", "|---|---|---|---|---|"]
    for e in events:
        if e["kind"] in ("relative", "pending"):
            lines.append(f"| {e['title']} | {describe_rule(e)} | {BADGE[e['verification']]} | {_link(root, e)} | {e.get('notes', '-')} |")

    lines += ["", "## 7. Celah Verifikasi (Perlu Tindak Lanjut)", "", "| ID | Status | Tindak lanjut |", "|---|---|---|"]
    for e in events:
        if e["verification"] in ("hipotesis", "sumber-web-sekunder"):
            lines.append(f"| `{e['id']}` | {BADGE[e['verification']]} | {e.get('notes', 'Verifikasi ke dokumen resmi.')} |")
    return "\n".join(lines) + "\n"
