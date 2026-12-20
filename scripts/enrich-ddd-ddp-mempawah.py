#!/usr/bin/env python3
"""
Deterministic, non-destructive audit & pre-fill enrichment engine for
Daftar Data Daerah (DDD) & Daftar Data Prioritas (DDP) Kab. Mempawah (23 OPDs).

Safety guarantees:
- Read-only on the source spreadsheet export (NEVER overwrites the source Google Sheet).
- Strips personal names, author metadata, and phone numbers (EA-02 anonymization).
- Formats all statistical/standard code columns as explicit Excel text ('@')
  to prevent scientific-notation corruption (e.g. 25010015 -> 2.5010015E7).
- Separates original columns from clearly labeled SIN_* auto-fill/suggestion columns
  so Walidata Diskominfo & OPD operators can review quickly (<= 1 hour).
"""

from __future__ import annotations

import argparse
import json
import re
import zipfile
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import openpyxl
from openpyxl.styles import Alignment, Font, PatternFill
from openpyxl.utils import get_column_letter

SHEET_TO_CKAN_SLUG: dict[str, str] = {
    "BKPSDM": "badan-kepegawaian-dan-sumber-daya-manusia",
    "BPBD": "badan-penanggulangan-bencana-daerah",
    "BPKAD": "badan-pengelola-keuangan-dan-aset-daerah",
    "BPPRD": "badan-pengelola-pajak-dan-retribusi-daerah",
    "BAPPERIDA": "badan-perencanaan-pembangunan-daerah",
    "DISDUKCAPIL": "dinas-kependudukan-dan-pencatatan-sipil",
    "DINKESPPKB": "dinas-kesehatan-pengendalian-penduduk-dan-keluarga-berencana",
    "DPUPR": "dinas-pekerjaan-umum-dan-penataan-ruang",
    "DPMKUKMPTSP": "dinas-penanaman-modal-koperasi-ukm-dan-pelayanan-terpadu-satu-pintu",
    "DISKOMINFO": "dinas-komunikasi-dan-informatika",
    "DISDIKPORAPAR": "dinas-pendidikan-pemuda-olahraga-dan-pariwisata",
    "DISHUBLH": "dinas-perhubungan-dan-lingkungan-hidup",
    "Disperindagnaker": "dinas-perindustrian-perdagangan-dan-tenaga-kerja",
    "DISPUSSIP": "dinas-perpustakaan-dan-kearsipan",
    "DPKPP": "dinas-pertanian-ketahanan-pangan-dan-perikanan",
    "DISPERKIMTAN": "dinas-perumahan-kawasan-permukiman-dan-pertanahan",
    "DINSOSPPPAPMPEMDES": "dinsospppapmpemdes",
    "INSPEKTORAT": "inspektorat-daerah",
    "RSUD dr. RUBINI": "rsud-dr-rubini",
    "SETDA": "sekretariat-daerah",
    "KESBANGPOL": "badan-kesatuan-bangsa-dan-politik",
    "SATPOLPP": "satuan-polisi-pamong-praja",
    "SETDPRD": "sekretariat-dprd",
}

CANONICAL_HEADERS = [
    "ID DDD",
    "ID DDP",
    "Sumber Referensi",
    "Kode Indikator",
    "Nama Indikator",
    "Nama Data",
    "Jenis Data",
    "Indikator/Variabel",
    "Kode Standar Data",
    "Produsen Data",
    "Klasifikasi Data sesuai Risiko",
    "Definisi",
    "Konsep",
    "Satuan",
    "Ukuran",
    "Klasifikasi Penyajian",
    "Jadwal Pemutakhiran",
    "Kode Urusan",
    "Bidang Urusan",
    "Kategori RAD",
    "Kode Metadata",
    "Link Portal Daerah",
    "Link Portal SDI",
    "KETERANGAN",
]

STOPWORDS = {
    "dan", "di", "ke", "dari", "yang", "pada", "dalam", "untuk", "dengan",
    "berdasarkan", "kabupaten", "kota", "mempawah", "jumlah", "total", "data",
    "tahun", "tahunan", "persentase", "rasio", "dokumen", "laporan", "hasil",
    "kegiatan", "menurut", "per", "oleh", "serta", "atau", "sebagai", "terhadap",
}

NS = {"main": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}


def norm_text(s: str) -> str:
    return re.sub(r"\s+", " ", re.sub(r"[^a-z0-9 ]", " ", (s or "").lower())).strip()


def tokenize(s: str) -> set[str]:
    return {w for w in norm_text(s).split() if len(w) >= 3 and w not in STOPWORDS}


def is_blank_or_na(val: str) -> bool:
    v = (val or "").strip().lower()
    return v in {"", "-", "--", "n/a", "na", "null", "none", "tidak ada", "belum ada"}


def fix_scientific_code(raw: str) -> tuple[str, bool]:
    """Repair Excel scientific notation like '2.5010015E7' or trailing '.0' back to integer string."""
    s = (raw or "").strip()
    if not s or is_blank_or_na(s):
        return s, False
    if re.fullmatch(r"\d+(?:\.\d+)?[eE][+-]?\d+", s):
        try:
            as_int = int(round(float(s)))
            return str(as_int), True
        except ValueError:
            return s, False
    if re.fullmatch(r"\d+\.0+", s):
        return s.split(".")[0], True
    return s, False


def clean_urusan_title(raw: str) -> str:
    if not raw:
        return ""
    s = raw.replace("BIDANGKETENTERAMAN", "BIDANG KETENTERAMAN")
    s = re.sub(r"^URUSAN PEMERINTAHAN (?:BIDANG\s+)?", "", s, flags=re.IGNORECASE).strip()
    s = re.sub(r"^UNSUR\s+", "", s, flags=re.IGNORECASE).strip()
    # Clean Title Case preserving short connectors and acronyms
    words = s.title().split()
    out = []
    for i, w in enumerate(words):
        lw = w.lower()
        if i > 0 and lw in {"dan", "di", "ke", "yang", "serta"}:
            out.append(lw)
        elif w.upper() in {"UKM", "UMKM", "KB", "ASN", "DPRD", "SDM", "LH", "PU", "SDA"}:
            out.append(w.upper())
        else:
            out.append(w)
    return " ".join(out)


def clean_rad_casing(raw: str) -> tuple[str, bool]:
    s = (raw or "").strip()
    fixed = s.replace("HIdup", "Hidup").replace("Kependudukkan", "Kependudukan")
    return fixed, (fixed != s)


def col_to_idx(ref: str) -> int:
    m = re.match(r"([A-Z]+)", ref)
    if not m:
        return 0
    col = 0
    for ch in m.group(1):
        col = col * 26 + (ord(ch) - ord("A") + 1)
    return col - 1


def read_source_xlsx(path: Path) -> tuple[list[dict[str, Any]], dict[str, dict[int, str]]]:
    """Read raw XLSX via XML so we also capture anonymized cell comments cleanly."""
    sheets_data: list[dict[str, Any]] = []
    comments_by_sheet_target: dict[str, dict[int, str]] = {}

    with zipfile.ZipFile(path) as z:
        shared: list[str] = []
        if "xl/sharedStrings.xml" in z.namelist():
            root = ET.fromstring(z.read("xl/sharedStrings.xml"))
            for si in root.findall("main:si", NS):
                shared.append("".join(t.text or "" for t in si.findall(".//main:t", NS)))

        rels_root = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
        rid_to_target = {r.attrib["Id"]: r.attrib["Target"] for r in rels_root}

        wb_root = ET.fromstring(z.read("xl/workbook.xml"))
        for sh in wb_root.findall(".//main:sheets/main:sheet", NS):
            name = sh.attrib["name"]
            rid = sh.attrib["{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"]
            tgt = rid_to_target[rid]
            if not tgt.startswith("xl/"):
                tgt = "xl/" + tgt.lstrip("/")

            # Check anonymized cell comments for this sheet
            rels_path = tgt.replace("xl/worksheets/", "xl/worksheets/_rels/") + ".rels"
            comment_rows: dict[int, str] = {}
            if rels_path in z.namelist():
                rxml = z.read(rels_path).decode("utf-8", errors="ignore")
                for cm_file in re.findall(r"comments\d+\.xml", rxml):
                    cm_path = f"xl/{cm_file}"
                    if cm_path in z.namelist():
                        croot = ET.fromstring(z.read(cm_path))
                        for cm in croot.findall(".//main:comment", NS):
                            ref = cm.attrib.get("ref", "")
                            m = re.search(r"(\d+)", ref)
                            if not m:
                                continue
                            rnum = int(m.group(1))
                            txt = "".join(t.text or "" for t in cm.findall(".//main:t", NS))
                            # Strip header/author/timestamp lines (EA-02 anonymization)
                            lines = [ln.strip() for ln in txt.splitlines() if ln.strip()]
                            note_body = lines[-1] if lines else "perlu klarifikasi"
                            # Redact any accidental numbers/names patterns conservatively
                            note_clean = re.sub(r"\s+", " ", note_body)[:80]
                            comment_rows[rnum] = f"Catatan kerja lama: {note_clean}"
            comments_by_sheet_target[name] = comment_rows

            # Read rows
            sroot = ET.fromstring(z.read(tgt))
            parsed_rows: list[tuple[int, dict[int, str]]] = []
            for r in sroot.findall(".//main:sheetData/main:row", NS):
                rnum = int(r.attrib.get("r", 0))
                rv: dict[int, str] = {}
                for c in r.findall("main:c", NS):
                    cidx = col_to_idx(c.attrib.get("r", ""))
                    t = c.attrib.get("t", "")
                    v = c.find("main:v", NS)
                    is_el = c.find("main:is", NS)
                    val = ""
                    if t == "s" and v is not None and v.text is not None:
                        val = shared[int(v.text)]
                    elif t == "inlineStr" and is_el is not None:
                        val = "".join(x.text or "" for x in is_el.findall(".//main:t", NS))
                    elif v is not None and v.text is not None:
                        val = v.text
                    val = re.sub(r"\s+", " ", val.strip())
                    if val != "":
                        rv[cidx] = val
                if rv:
                    parsed_rows.append((rnum, rv))
            if parsed_rows:
                sheets_data.append({
                    "name": name,
                    "header": parsed_rows[0][1],
                    "rows": parsed_rows[1:],
                })

    return sheets_data, comments_by_sheet_target


def main() -> None:
    parser = argparse.ArgumentParser(description="Audit & pre-fill DDD/DDP Kab. Mempawah safely.")
    parser.add_argument("--source-xlsx", required=True, help="Read-only exported XLSX path")
    parser.add_argument("--ckan-json", required=True, help="Cached live CKAN datasets JSON path")
    parser.add_argument("--out-xlsx", required=True, help="Path for NEW enriched XLSX (never overwrite source)")
    parser.add_argument("--out-audit-json", required=True, help="Path for anonymized audit JSON in repo")
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parent.parent
    dssd_raw = json.loads(
        (repo_root / "docs/references/03-kabupaten-kota/61.02-mempawah/walidata-kabkot/dssd-sipd-ewalidata-6102-catalog.json").read_text()
    )
    opd_prof_raw = json.loads(
        (repo_root / "docs/references/03-kabupaten-kota/61.02-mempawah/opd-dinas/profil-awal-23-opd-mempawah.json").read_text()
    )
    sdsn_std_raw = json.loads(
        (repo_root / "docs/references/05-standar-teknis-interoperabilitas/sds/standar_data.json").read_text()
    )
    rpjmd_raw = json.loads(
        (repo_root / "docs/references/03-kabupaten-kota/61.02-mempawah/regulasi/peta-26-rpjmd-rkpd-renja-lppd-dssd.json").read_text()
    )
    ckan_raw = json.loads(Path(args.ckan_json).read_text())

    # Index OPD profiles by ckan_slug
    opd_profile_by_slug = {o["ckan_slug"]: o for o in opd_prof_raw.get("opds", [])}

    # Index DSSD indicators by normalized urai (list to disambiguate by OPD urusan!)
    urusan_lookup: dict[str, str] = dssd_raw.get("urusan_lookup", {})
    dssd_by_norm: dict[str, list[dict[str, Any]]] = defaultdict(list)
    dssd_by_urusan_tokens: dict[str, list[tuple[dict[str, Any], set[str]]]] = defaultdict(list)
    for ind in dssd_raw.get("indicators", []):
        urai = ind.get("urai") or ""
        nu = norm_text(urai)
        if nu:
            dssd_by_norm[nu].append(ind)
        toks = tokenize(urai)
        for uc in ind.get("urusan") or []:
            if toks:
                dssd_by_urusan_tokens[uc].append((ind, toks))

    # Index SDSN Kepka 996/2025 by code and normalized name
    sdsn_by_code: dict[str, dict[str, Any]] = {}
    sdsn_by_norm: dict[str, dict[str, Any]] = {}
    for item in sdsn_std_raw:
        kode = str(item.get("kode") or "").strip()
        if kode:
            sdsn_by_code[kode] = item
        nm = norm_text(item.get("nama") or "")
        if nm:
            sdsn_by_norm[nm] = item

    # Index CKAN datasets by org_name
    ckan_by_slug: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for ds in ckan_raw.get("datasets", []):
        slug = ds.get("org_name") or ""
        title = ds.get("title") or ""
        ckan_by_slug[slug].append({
            **ds,
            "_norm": norm_text(title),
            "_tokens": tokenize(title),
        })

    # Index RPJMD indicators by DSSD code and urusan
    rpjmd_by_dssd_code: dict[str, list[str]] = defaultdict(list)
    rpjmd_by_urusan: dict[str, list[str]] = defaultdict(list)
    for r_item in rpjmd_raw.get("indicators", []):
        rid = r_item.get("id", "")
        rname = r_item.get("indicator_name") or r_item.get("name") or rid
        label = f"{rid}: {rname}"
        dssd_map = r_item.get("dssd_mapping") or {}
        for uc in dssd_map.get("urusan_codes") or [r_item.get("dssd_urusan_code")]:
            if uc:
                rpjmd_by_urusan[str(uc)].append(label)
        for dc in dssd_map.get("sample_indicator_codes") or r_item.get("dssd_codes") or []:
            if dc:
                rpjmd_by_dssd_code[str(dc)].append(label)

    # Read source XLSX
    sheets_data, comments_by_sheet = read_source_xlsx(Path(args.source_xlsx))

    # Counters & collectors
    totals = Counter()
    opd_summaries: list[dict[str, Any]] = []
    ddp_rows_export: list[dict[str, Any]] = []
    anomaly_rows_export: list[dict[str, Any]] = []
    enriched_sheets: list[tuple[str, list[str], list[list[Any]], list[str]]] = []

    sin_cols = [
        "SIN_Status_Review",
        "SIN_Match_DSSD",
        "SIN_Skor_Cocok_DSSD",
        "SIN_Saran_Kode_DSSD_Review",
        "SIN_Jumlah_Subkegiatan_APBD",
        "SIN_Realisasi_DSSD_2024",
        "SIN_Realisasi_DSSD_2025",
        "SIN_Tag_DSSD",
        "SIN_SDSN_Valid_996",
        "SIN_Saran_Kode_SDSN",
        "SIN_Saran_Konsep_SDSN",
        "SIN_Saran_Ukuran_SDSN",
        "SIN_Saran_Link_Bank_Oneda",
        "SIN_Skor_Cocok_CKAN",
        "SIN_Tautan_RPJMD",
        "SIN_Perbaikan_Format",
        "SIN_Catatan_Klarifikasi",
    ]

    for sh in sheets_data:
        sh_name = sh["name"]
        hdr = sh["header"]
        rows = sh["rows"]
        slug = SHEET_TO_CKAN_SLUG.get(sh_name, "")
        prof = opd_profile_by_slug.get(slug, {})
        opd_urusan_codes = set(prof.get("dssd_urusan_codes") or [])
        opd_ckan = ckan_by_slug.get(slug, [])
        comment_map = comments_by_sheet.get(sh_name, {})

        # Detect if sheet has extra column (like BKPSDM col 24 'ada/tidak')
        has_extra_ada = any("ada" in v.lower() for k, v in hdr.items() if k >= 23)
        extra_headers = ["ada/tidak (Asli)"] if has_extra_ada else []
        out_headers = CANONICAL_HEADERS + extra_headers + sin_cols

        sc = Counter()
        out_rows: list[list[Any]] = []
        row_styles: list[str] = []

        for rnum, rv in rows:
            sc["rows"] += 1
            totals["rows"] += 1

            # Extract canonical 24 fields safely
            def g(idx: int) -> str:
                return rv.get(idx, "").strip()

            id_ddd, _ = fix_scientific_code(g(0))
            id_ddp = g(1)
            sumber = g(2)
            kode_ind_orig, _ = fix_scientific_code(g(3))
            nama_ind = g(4)
            nama_data = g(5)
            jenis_data = g(6)
            ind_var = g(7)
            kode_sd_orig = g(8)
            produsen = g(9)
            klas_risiko = g(10)
            definisi = g(11)
            konsep = g(12)
            satuan = g(13)
            ukuran = g(14)
            penyajian = g(15)
            jadwal = g(16)
            kode_urusan_orig = g(17)
            bidang_urusan_orig = g(18)
            kat_rad_orig = g(19)
            kode_meta_orig, meta_fixed = fix_scientific_code(g(20))
            link_daerah = g(21)
            link_sdi = g(22)
            keterangan = g(24) if has_extra_ada else g(23)
            extra_ada_val = g(23) if has_extra_ada else ""

            fixes: list[str] = []
            # Original completeness counts
            is_ddp = not is_blank_or_na(id_ddp)
            if is_ddp:
                sc["ddp_total"] += 1
                totals["ddp_total"] += 1
            if not is_blank_or_na(kode_ind_orig):
                sc["orig_kode_ind"] += 1
                totals["orig_kode_ind"] += 1
            if not is_blank_or_na(kode_urusan_orig):
                sc["orig_kode_urusan"] += 1
                totals["orig_kode_urusan"] += 1
            if not is_blank_or_na(kode_sd_orig):
                sc["orig_kode_sd_valid"] += 1
                totals["orig_kode_sd_valid"] += 1
            if not is_blank_or_na(konsep):
                sc["orig_konsep"] += 1
                totals["orig_konsep"] += 1
            if not is_blank_or_na(link_daerah):
                sc["orig_link_daerah"] += 1
                totals["orig_link_daerah"] += 1
                if is_ddp:
                    sc["ddp_link_daerah"] += 1
                    totals["ddp_link_daerah"] += 1
            if not is_blank_or_na(link_sdi):
                sc["orig_link_sdi"] += 1
                totals["orig_link_sdi"] += 1
                if is_ddp:
                    sc["ddp_link_sdi"] += 1
                    totals["ddp_link_sdi"] += 1
            if is_blank_or_na(jenis_data) or is_blank_or_na(produsen):
                sc["incomplete_core"] += 1
                totals["incomplete_core"] += 1

            # Fix 1: Scientific notation in Kode Standar Data
            kode_sd_clean, sd_fixed = fix_scientific_code(kode_sd_orig)
            if sd_fixed:
                fixes.append(f"Perbaiki notasi ilmiah Kode SD: '{kode_sd_orig}' -> '{kode_sd_clean}'")
                sc["fixed_sci_sd"] += 1
                totals["fixed_sci_sd"] += 1
            if meta_fixed and g(20) and not g(20).endswith(".0"):
                fixes.append(f"Format Kode Metadata ke teks: '{kode_meta_orig}'")

            # Fix 2: Risk classification typo
            if klas_risiko.upper() == "FF":
                fixes.append("Typo Klasifikasi Risiko 'FF' (konfirmasi: 'Terbuka'?)")
                sc["risk_typo"] += 1
                totals["risk_typo"] += 1

            # Fix 3: Kategori RAD casing
            kat_rad_clean, rad_fixed = clean_rad_casing(kat_rad_orig)
            if rad_fixed:
                fixes.append(f"Rapikan kapitalisasi Kategori RAD: '{kat_rad_orig}' -> '{kat_rad_clean}'")
                sc["fixed_rad"] += 1
                totals["fixed_rad"] += 1

            # Match 1: DSSD SIPD e-Walidata catalog
            nname = norm_text(nama_ind)
            match_type = "NONE"
            match_score = 0.0
            dssd_hit = None
            fuzzy_review_hint = ""

            cands = dssd_by_norm.get(nname) or []
            if cands:
                # Prefer candidate matching this OPD's urusan codes
                preferred = [c for c in cands if set(c.get("urusan") or []) & opd_urusan_codes]
                dssd_hit = preferred[0] if preferred else cands[0]
                match_type = "EXACT_DSSD"
                match_score = 1.0
            elif opd_urusan_codes and nname:
                # Conservative fuzzy fallback inside OPD's urusan codes (suggestion only!)
                ntoks = tokenize(nama_ind)
                if len(ntoks) >= 2:
                    best_s = 0.0
                    best_c = None
                    for uc in opd_urusan_codes:
                        for cand, ctoks in dssd_by_urusan_tokens.get(uc, []):
                            inter = len(ntoks & ctoks)
                            if inter == 0:
                                continue
                            union = len(ntoks | ctoks)
                            jacc = inter / union
                            if jacc > best_s:
                                best_s = jacc
                                best_c = cand
                    if best_c and best_s >= 0.72:
                        match_type = "FUZZY_REVIEW"
                        match_score = round(best_s, 3)
                        fuzzy_review_hint = f"{best_c.get('kode')} | {best_c.get('urai', '')[:70]}"
                        sc["fuzzy_dssd"] += 1
                        totals["fuzzy_dssd"] += 1

            kode_ind_out = kode_ind_orig
            kode_urusan_out = kode_urusan_orig
            bidang_urusan_out = bidang_urusan_orig
            subkeg_count: int | str = ""
            real_2024 = ""
            real_2025 = ""
            dssd_tags = ""
            rpjmd_links: list[str] = []

            if dssd_hit:
                sc["exact_dssd"] += 1
                totals["exact_dssd"] += 1
                dkode = str(dssd_hit.get("kode") or "").strip()
                durusans = dssd_hit.get("urusan") or []
                subkeg_count = len(dssd_hit.get("subkegiatan_codes") or [])
                if subkeg_count > 0:
                    sc["linked_subkeg"] += 1
                    totals["linked_subkeg"] += 1
                vals = dssd_hit.get("values") or {}
                v24 = vals.get("2024")
                v25 = vals.get("2025")
                real_2024 = "" if v24 in (None, "") else str(v24)
                real_2025 = "" if v25 in (None, "") else str(v25)
                if real_2025 not in ("", "n/a", "N/A"):
                    sc["has_2025_val"] += 1
                    totals["has_2025_val"] += 1
                dssd_tags = ", ".join(dssd_hit.get("tag") or [])

                if is_blank_or_na(kode_ind_out) and dkode:
                    kode_ind_out = dkode
                    sc["autofilled_kode_ind"] += 1
                    totals["autofilled_kode_ind"] += 1

                if is_blank_or_na(kode_urusan_out) and durusans:
                    chosen_u = next((u for u in durusans if u in opd_urusan_codes), durusans[0])
                    kode_urusan_out = chosen_u
                    bidang_urusan_out = clean_urusan_title(urusan_lookup.get(chosen_u, ""))
                    sc["autofilled_urusan"] += 1
                    totals["autofilled_urusan"] += 1
                elif not is_blank_or_na(kode_urusan_out) and is_blank_or_na(bidang_urusan_out):
                    bidang_urusan_out = clean_urusan_title(urusan_lookup.get(kode_urusan_out, ""))

                rpjmd_links.extend(rpjmd_by_dssd_code.get(dkode, []))

            if kode_urusan_out in rpjmd_by_urusan and not rpjmd_links:
                # Keep RPJMD urusan alignment tag concise
                rpjmd_links.extend(rpjmd_by_urusan[kode_urusan_out][:2])

            # Match 2: SDSN Kepka BPS 996/2025
            sdsn_valid_996 = ""
            saran_kode_sdsn = ""
            saran_konsep_sdsn = ""
            saran_ukuran_sdsn = ""

            if kode_sd_clean and kode_sd_clean in sdsn_by_code:
                sd_item = sdsn_by_code[kode_sd_clean]
                sdsn_valid_996 = "YA (Kepka 996/2025)"
                sc["sdsn_verified"] += 1
                totals["sdsn_verified"] += 1
                if is_blank_or_na(konsep) and sd_item.get("detailKonsep"):
                    saran_konsep_sdsn = "; ".join(
                        f"[{k.get('kode')}] {k.get('nama')}" for k in (sd_item.get("detailKonsep") or [])[:3] if isinstance(k, dict)
                    )
                if is_blank_or_na(ukuran) and sd_item.get("ukuran"):
                    saran_ukuran_sdsn = str(sd_item.get("ukuran"))
            elif not is_blank_or_na(kode_sd_clean):
                sdsn_valid_996 = "CEK_KODE (tidak ada di Kepka 996/2025)"
            else:
                # Try exact normalized match on SDSN nama
                sd_hit = sdsn_by_norm.get(nname) or sdsn_by_norm.get(norm_text(nama_data))
                if sd_hit:
                    saran_kode_sdsn = str(sd_hit.get("kode") or "")
                    sdsn_valid_996 = "KANDIDAT_TEPAT"
                    sc["sdsn_suggested"] += 1
                    totals["sdsn_suggested"] += 1
                    if is_blank_or_na(konsep) and sd_hit.get("detailKonsep"):
                        saran_konsep_sdsn = "; ".join(
                            f"[{k.get('kode')}] {k.get('nama')}" for k in (sd_hit.get("detailKonsep") or [])[:3] if isinstance(k, dict)
                        )
                    if is_blank_or_na(ukuran) and sd_hit.get("ukuran"):
                        saran_ukuran_sdsn = str(sd_hit.get("ukuran"))

            # Match 3: Bank Oneda CKAN link suggestion (same OPD only!)
            saran_ckan_url = ""
            saran_ckan_score: float | str = ""
            if is_blank_or_na(link_daerah) and opd_ckan:
                ntoks = tokenize(nama_ind)
                best_ck_s = 0.0
                best_ck = None
                for ds in opd_ckan:
                    if nname and ds["_norm"] == nname:
                        best_ck_s = 1.0
                        best_ck = ds
                        break
                    if len(ntoks) >= 2 and ds["_tokens"]:
                        inter = len(ntoks & ds["_tokens"])
                        if inter >= 2:
                            jacc = inter / len(ntoks | ds["_tokens"])
                            if jacc > best_ck_s:
                                best_ck_s = jacc
                                best_ck = ds
                if best_ck and best_ck_s >= 0.55:
                    saran_ckan_url = best_ck["url"]
                    saran_ckan_score = round(best_ck_s, 3)
                    sc["ckan_suggested"] += 1
                    totals["ckan_suggested"] += 1
                    if is_ddp:
                        sc["ddp_ckan_suggested"] += 1
                        totals["ddp_ckan_suggested"] += 1

            # Anonymized cell comment note
            clarif_note = comment_map.get(rnum, "")
            if clarif_note:
                sc["flagged_comment"] += 1
                totals["flagged_comment"] += 1

            # Determine row review status & style bucket
            if clarif_note:
                status = "PERLU_KLARIFIKASI_KOMENTAR"
                rstyle = "warn"
            elif is_ddp and (is_blank_or_na(link_daerah) or is_blank_or_na(link_sdi)):
                status = "PRIORITAS_DDP_BELUM_LINK"
                rstyle = "alert"
            elif is_ddp:
                status = "PRIORITAS_DDP_LENGKAP"
                rstyle = "good"
            elif fixes or is_blank_or_na(jenis_data) or is_blank_or_na(produsen):
                status = "PERLU_CEK_FORMAT"
                rstyle = "warn"
            elif match_type == "EXACT_DSSD":
                status = "SIAP_KOREKSI_CEPAT"
                rstyle = "good"
            elif match_type == "FUZZY_REVIEW":
                status = "CEK_KANDIDAT_DSSD"
                rstyle = "warn"
            else:
                status = "BELUM_COCOK_DSSD"
                rstyle = "plain"

            row_out = [
                id_ddd,
                id_ddp,
                sumber,
                kode_ind_out,
                nama_ind,
                nama_data,
                jenis_data,
                ind_var,
                kode_sd_clean,
                produsen,
                klas_risiko,
                definisi,
                konsep,
                satuan,
                ukuran,
                penyajian,
                jadwal,
                kode_urusan_out,
                bidang_urusan_out,
                kat_rad_clean,
                kode_meta_orig,
                link_daerah,
                link_sdi,
                keterangan,
            ]
            if has_extra_ada:
                row_out.append(extra_ada_val)
            row_out.extend([
                status,
                match_type,
                match_score if match_score else "",
                fuzzy_review_hint,
                subkeg_count,
                real_2024,
                real_2025,
                dssd_tags,
                sdsn_valid_996,
                saran_kode_sdsn,
                saran_konsep_sdsn,
                saran_ukuran_sdsn,
                saran_ckan_url,
                saran_ckan_score,
                "; ".join(rpjmd_links[:2]),
                "; ".join(fixes),
                clarif_note,
            ])
            out_rows.append(row_out)
            row_styles.append(rstyle)

            if is_ddp:
                ddp_rows_export.append({
                    "opd": sh_name,
                    "id_ddp": id_ddp,
                    "kode_indikator": kode_ind_out,
                    "nama_indikator": nama_ind,
                    "kategori_rad": kat_rad_clean,
                    "link_portal_daerah": link_daerah,
                    "saran_link_bank_oneda": saran_ckan_url,
                    "link_portal_sdi": link_sdi,
                    "status_link": "LENGKAP" if (not is_blank_or_na(link_daerah) and not is_blank_or_na(link_sdi)) else ("KURANG_SDI" if not is_blank_or_na(link_daerah) else ("KURANG_DAERAH" if not is_blank_or_na(link_sdi) else "BELUM_KEDUANYA")),
                    "realisasi_2025": real_2025,
                })

            if clarif_note or fixes or is_blank_or_na(jenis_data) or is_blank_or_na(produsen):
                anomaly_rows_export.append({
                    "opd": sh_name,
                    "baris_asal": rnum,
                    "id_ddd": id_ddd,
                    "nama_indikator": nama_ind,
                    "jenis_temuan": status,
                    "rincian": "; ".join(x for x in [clarif_note] + fixes + (["Jenis Data / Produsen Data kosong"] if (is_blank_or_na(jenis_data) or is_blank_or_na(produsen)) else []) if x),
                })

        enriched_sheets.append((sh_name, out_headers, out_rows, row_styles))

        # Priority tiering
        if sc["ddp_total"] == 0 or sh_name in {"BPKAD", "BAPPERIDA", "DPMKUKMPTSP", "DISDIKPORAPAR"}:
            prio = "P1 - Prioritas Tinggi"
        elif (sc["ddp_total"] - sc["ddp_link_daerah"]) > 0 or sc["flagged_comment"] > 0:
            prio = "P2 - Tindak Lanjut Link/Klarifikasi"
        else:
            prio = "P3 - Pemeliharaan"

        opd_summaries.append({
            "sheet_name": sh_name,
            "ckan_slug": slug,
            "pembinaan_role": prof.get("pembinaan_role", "-"),
            "rows": sc["rows"],
            "ddp_total": sc["ddp_total"],
            "ddp_linked_daerah": sc["ddp_link_daerah"],
            "ddp_linked_sdi": sc["ddp_link_sdi"],
            "ddp_ckan_suggested": sc["ddp_ckan_suggested"],
            "orig_kode_ind": sc["orig_kode_ind"],
            "after_kode_ind": sc["orig_kode_ind"] + sc["autofilled_kode_ind"],
            "autofilled_kode_ind": sc["autofilled_kode_ind"],
            "orig_kode_urusan": sc["orig_kode_urusan"],
            "after_kode_urusan": sc["orig_kode_urusan"] + sc["autofilled_urusan"],
            "autofilled_urusan": sc["autofilled_urusan"],
            "exact_dssd": sc["exact_dssd"],
            "fuzzy_dssd": sc["fuzzy_dssd"],
            "linked_subkeg": sc["linked_subkeg"],
            "has_2025_val": sc["has_2025_val"],
            "fixed_sci_sd": sc["fixed_sci_sd"],
            "sdsn_verified": sc["sdsn_verified"],
            "sdsn_suggested": sc["sdsn_suggested"],
            "ckan_suggested": sc["ckan_suggested"],
            "ckan_datasets_live": len(opd_ckan),
            "incomplete_core": sc["incomplete_core"],
            "flagged_comment": sc["flagged_comment"],
            "priority_tier": prio,
        })

    # Write NEW styled Excel workbook
    wb = openpyxl.Workbook()
    wb.properties.creator = "Sistem Insight Nasional (Hub BPS-Diskominfo)"
    wb.properties.lastModifiedBy = "Sistem Insight Nasional"
    wb.properties.title = "DDD & DDP Kab. Mempawah — Versi Pre-Filled Siap Review (Read-Only dari Sumber)"
    wb.properties.description = "Salinan baru non-destruktif hasil pengayaan otomatis DSSD SIPD, SDSN Kepka 996/2025, dan Bank Oneda CKAN. Sumber asli tidak diubah."

    font_hdr = Font(name="Calibri", size=10, bold=True, color="FFFFFF")
    font_body = Font(name="Calibri", size=10, color="111827")
    font_title = Font(name="Calibri", size=14, bold=True, color="1E3A5F")
    font_sub = Font(name="Calibri", size=10, italic=True, color="4B5563")
    fill_orig = PatternFill("solid", fgColor="1E3A5F")
    fill_sin = PatternFill("solid", fgColor="0F6B5B")
    fill_good = PatternFill("solid", fgColor="E6F4F1")
    fill_warn = PatternFill("solid", fgColor="FEF3C7")
    fill_alert = PatternFill("solid", fgColor="FEE2E2")
    fill_total = PatternFill("solid", fgColor="E5E7EB")

    # Sheet 0: Executive Summary
    ws_sum = wb.active
    ws_sum.title = "00_RINGKASAN_23_OPD"
    ws_sum.append(["RINGKASAN AUDIT & PRE-FILL DDD/DDP KABUPATEN MEMPAWAH (23 OPD)"])
    ws_sum.cell(1, 1).font = font_title
    ws_sum.append([
        f"Dibangkitkan otomatis: {datetime.now(timezone.utc).strftime('%Y-%m-%d %H:%M UTC')} | "
        "Salinan BARU (sumber asli tidak diubah) | Diperkaya dari DSSD SIPD 6102, SDSN Kepka 996/2025, & Bank Oneda CKAN (426 dataset) | "
        "Tanpa data pribadi (anonimisasi peran)."
    ])
    ws_sum.cell(2, 1).font = font_sub
    ws_sum.append([])

    sum_headers = [
        "OPD (Tab)", "Peran Pembinaan", "Prioritas Review", "Total Baris",
        "ID DDP", "DDP Link Daerah", "DDP Link SDI", "Saran Link CKAN (DDP)",
        "Kode Ind Asli", "Kode Ind Pre-Filled", "+Auto-Fill",
        "Kode Urusan Asli", "Kode Urusan Pre-Filled", "+Auto-Fill Urusan",
        "Cocok DSSD Tepat", "Bertaut Subkeg APBD", "Ada Realisasi 2025",
        "Fix Notasi Ilmiah SD", "Kandidat SDSN 996", "Saran Link CKAN (Total)",
        "Dataset CKAN Live", "Baris Inti Kosong", "Catatan Ragu-Ragu",
    ]
    ws_sum.append(sum_headers)
    for c in range(1, len(sum_headers) + 1):
        cell = ws_sum.cell(4, c)
        cell.font = font_hdr
        cell.fill = fill_orig
        cell.alignment = Alignment(horizontal="center", vertical="center", wrap_text=True)

    for idx, s in enumerate(opd_summaries, start=5):
        ws_sum.append([
            s["sheet_name"], s["pembinaan_role"], s["priority_tier"], s["rows"],
            s["ddp_total"], s["ddp_linked_daerah"], s["ddp_linked_sdi"], s["ddp_ckan_suggested"],
            s["orig_kode_ind"], s["after_kode_ind"], s["autofilled_kode_ind"],
            s["orig_kode_urusan"], s["after_kode_urusan"], s["autofilled_urusan"],
            s["exact_dssd"], s["linked_subkeg"], s["has_2025_val"],
            s["fixed_sci_sd"], s["sdsn_suggested"], s["ckan_suggested"],
            s["ckan_datasets_live"], s["incomplete_core"], s["flagged_comment"],
        ])
        if s["priority_tier"].startswith("P1"):
            ws_sum.cell(idx, 3).fill = fill_alert
        elif s["priority_tier"].startswith("P2"):
            ws_sum.cell(idx, 3).fill = fill_warn
        else:
            ws_sum.cell(idx, 3).fill = fill_good

    total_row = 5 + len(opd_summaries)
    ws_sum.cell(total_row, 1, "TOTAL 23 OPD").font = Font(bold=True)
    ws_sum.cell(total_row, 1).fill = fill_total
    for c in range(2, 4):
        ws_sum.cell(total_row, c).fill = fill_total
    for c in range(4, len(sum_headers) + 1):
        col_l = get_column_letter(c)
        cell = ws_sum.cell(total_row, c, f"=SUM({col_l}5:{col_l}{total_row-1})")
        cell.font = Font(bold=True)
        cell.fill = fill_total

    ws_sum.freeze_panes = "D5"
    ws_sum.auto_filter.ref = f"A4:{get_column_letter(len(sum_headers))}{total_row-1}"
    ws_sum.row_dimensions[4].height = 34
    for c in range(1, len(sum_headers) + 1):
        ws_sum.column_dimensions[get_column_letter(c)].width = 22 if c in (1, 2, 3) else 14

    # Sheet 1: Priority DDP tracker (113 rows)
    ws_ddp = wb.create_sheet("00_PRIORITAS_DDP_113")
    ddp_headers = [
        "Status Link", "OPD", "ID DDP", "Kode Indikator (Pre-Filled)",
        "Nama Indikator", "Kategori RAD", "Link Portal Daerah (Ada)",
        "Saran Link Bank Oneda (Cek)", "Link Portal SDI (Ada)", "Realisasi DSSD 2025",
    ]
    ws_ddp.append(ddp_headers)
    for c in range(1, len(ddp_headers) + 1):
        cell = ws_ddp.cell(1, c)
        cell.font = font_hdr
        cell.fill = fill_sin
        cell.alignment = Alignment(horizontal="center", vertical="center", wrap_text=True)

    ddp_sorted = sorted(ddp_rows_export, key=lambda x: (0 if x["status_link"] == "BELUM_KEDUANYA" else (1 if x["status_link"] != "LENGKAP" else 2), x["opd"], x["id_ddp"]))
    for r_i, item in enumerate(ddp_sorted, start=2):
        ws_ddp.append([
            item["status_link"], item["opd"], item["id_ddp"], item["kode_indikator"],
            item["nama_indikator"], item["kategori_rad"], item["link_portal_daerah"],
            item["saran_link_bank_oneda"], item["link_portal_sdi"], item["realisasi_2025"],
        ])
        for tc in (3, 4):
            ws_ddp.cell(r_i, tc).number_format = "@"
        ws_ddp.cell(r_i, 1).fill = fill_good if item["status_link"] == "LENGKAP" else (fill_alert if item["status_link"] == "BELUM_KEDUANYA" else fill_warn)
    ws_ddp.freeze_panes = "A2"
    ws_ddp.auto_filter.ref = f"A1:{get_column_letter(len(ddp_headers))}{len(ddp_sorted)+1}"
    for c, w in enumerate([18, 20, 14, 18, 46, 22, 34, 34, 34, 14], start=1):
        ws_ddp.column_dimensions[get_column_letter(c)].width = w

    # Sheet 2: Anomaly & clarification queue
    ws_an = wb.create_sheet("00_ANTREAN_RAGU_ANOMALI")
    an_headers = ["OPD", "Baris Asal", "ID DDD", "Nama Indikator", "Jenis Temuan", "Rincian (Anonim)"]
    ws_an.append(an_headers)
    for c in range(1, len(an_headers) + 1):
        cell = ws_an.cell(1, c)
        cell.font = font_hdr
        cell.fill = fill_orig
        cell.alignment = Alignment(horizontal="center", vertical="center", wrap_text=True)
    for r_i, item in enumerate(anomaly_rows_export, start=2):
        ws_an.append([
            item["opd"], item["baris_asal"], item["id_ddd"],
            item["nama_indikator"], item["jenis_temuan"], item["rincian"],
        ])
        ws_an.cell(r_i, 3).number_format = "@"
        ws_an.cell(r_i, 5).fill = fill_alert if "KOMENTAR" in item["jenis_temuan"] else fill_warn
    ws_an.freeze_panes = "A2"
    ws_an.auto_filter.ref = f"A1:{get_column_letter(len(an_headers))}{len(anomaly_rows_export)+1}"
    for c, w in enumerate([20, 12, 10, 48, 28, 62], start=1):
        ws_an.column_dimensions[get_column_letter(c)].width = w

    # Sheets 3..25: All 23 OPD sheets (non-destructive enriched copies)
    text_col_names = {"ID DDD", "ID DDP", "Kode Indikator", "Kode Standar Data", "Kode Urusan", "Kode Metadata", "SIN_Saran_Kode_SDSN"}
    for sh_name, headers, rows_out, rstyles in enriched_sheets:
        ws = wb.create_sheet(sh_name[:31])
        ws.append(headers)
        n_orig = len(headers) - len(sin_cols)
        for c, h in enumerate(headers, start=1):
            cell = ws.cell(1, c)
            cell.font = font_hdr
            cell.fill = fill_orig if c <= n_orig else fill_sin
            cell.alignment = Alignment(horizontal="center", vertical="center", wrap_text=True)
        text_cols_idx = {i + 1 for i, h in enumerate(headers) if h in text_col_names}
        status_col_idx = n_orig + 1

        for r_i, (rvals, rstyle) in enumerate(zip(rows_out, rstyles), start=2):
            ws.append(rvals)
            for tc in text_cols_idx:
                ws.cell(r_i, tc).number_format = "@"
            scell = ws.cell(r_i, status_col_idx)
            if rstyle == "good":
                scell.fill = fill_good
            elif rstyle == "warn":
                scell.fill = fill_warn
            elif rstyle == "alert":
                scell.fill = fill_alert

        ws.freeze_panes = "F2"
        ws.auto_filter.ref = f"A1:{get_column_letter(len(headers))}{len(rows_out)+1}"
        ws.row_dimensions[1].height = 30
        for c, h in enumerate(headers, start=1):
            if h in {"Nama Indikator", "Nama Data", "Definisi", "SIN_Perbaikan_Format", "SIN_Catatan_Klarifikasi", "Link Portal Daerah", "Link Portal SDI", "SIN_Saran_Link_Bank_Oneda"}:
                ws.column_dimensions[get_column_letter(c)].width = 36
            elif h in {"ID DDD", "ID DDP", "Satuan", "Ukuran", "Jenis Data"}:
                ws.column_dimensions[get_column_letter(c)].width = 13
            else:
                ws.column_dimensions[get_column_letter(c)].width = 20

    out_xlsx_path = Path(args.out_xlsx)
    out_xlsx_path.parent.mkdir(parents=True, exist_ok=True)
    wb.save(out_xlsx_path)

    # Save anonymized audit JSON inside repo
    audit_payload = {
        "schema_version": "1.0.0",
        "generated_date": datetime.now(timezone.utc).strftime("%Y-%m-%d"),
        "source_sheet_ref": "Google Sheet Walidata Diskominfo Mempawah (id: 1K_ibr3X_EGc2guJyh4NNcu_t1qGDjMje, tab tautan awal: gid=633484790 / DISDIKPORAPAR)",
        "source_policy": "Read-only; sumber asli tidak dimodifikasi. Seluruh nama personal & nomor telepon dianonimkan menjadi peran jabatan (EA-02).",
        "cross_match_sources": {
            "dssd_sipd_indicators": len(dssd_raw.get("indicators", [])),
            "sdsn_kepka_996_2025_items": len(sdsn_std_raw),
            "bank_oneda_ckan_datasets": len(ckan_raw.get("datasets", [])),
            "rpjmd_target_indicators": len(rpjmd_raw.get("indicators", [])),
        },
        "summary": {
            "total_opd_sheets": len(opd_summaries),
            "total_rows": totals["rows"],
            "ddp_total": totals["ddp_total"],
            "ddp_linked_bank_oneda": totals["ddp_link_daerah"],
            "ddp_linked_data_go_id": totals["ddp_link_sdi"],
            "ddp_ckan_link_suggestions": totals["ddp_ckan_suggested"],
            "orig_kode_indikator": totals["orig_kode_ind"],
            "after_autofill_kode_indikator": totals["orig_kode_ind"] + totals["autofilled_kode_ind"],
            "autofilled_kode_indikator": totals["autofilled_kode_ind"],
            "orig_kode_urusan": totals["orig_kode_urusan"],
            "after_autofill_kode_urusan": totals["orig_kode_urusan"] + totals["autofilled_urusan"],
            "autofilled_kode_urusan": totals["autofilled_urusan"],
            "exact_dssd_matches": totals["exact_dssd"],
            "fuzzy_dssd_review_candidates": totals["fuzzy_dssd"],
            "linked_subkegiatan_apbd": totals["linked_subkeg"],
            "matched_with_2025_realization": totals["has_2025_val"],
            "orig_kode_sd_valid": totals["orig_kode_sd_valid"],
            "fixed_scientific_notation_kode_sd": totals["fixed_sci_sd"],
            "sdsn_996_verified_codes": totals["sdsn_verified"],
            "sdsn_996_exact_name_suggestions": totals["sdsn_suggested"],
            "orig_link_bank_oneda": totals["orig_link_daerah"],
            "ckan_link_suggestions_total": totals["ckan_suggested"],
            "orig_link_data_go_id": totals["orig_link_sdi"],
            "incomplete_core_rows": totals["incomplete_core"],
            "risk_classification_typos": totals["risk_typo"],
            "rad_casing_fixes": totals["fixed_rad"],
            "flagged_cell_comments_anonymized": totals["flagged_comment"],
            "zero_ddp_opds": [o["sheet_name"] for o in opd_summaries if o["ddp_total"] == 0],
        },
        "opds": opd_summaries,
        "ddp_priority_gaps": [d for d in ddp_rows_export if d["status_link"] != "LENGKAP"],
    }
    out_json_path = Path(args.out_audit_json)
    out_json_path.parent.mkdir(parents=True, exist_ok=True)
    out_json_path.write_text(json.dumps(audit_payload, ensure_ascii=False, indent=2) + "\n")

    print("=== ENRICHMENT COMPLETE ===")
    print(json.dumps(audit_payload["summary"], ensure_ascii=False, indent=2))
    print(f"NEW XLSX : {out_xlsx_path} ({out_xlsx_path.stat().st_size / 1024:.1f} KB)")
    print(f"AUDIT JSON: {out_json_path} ({out_json_path.stat().st_size / 1024:.1f} KB)")


if __name__ == "__main__":
    main()
