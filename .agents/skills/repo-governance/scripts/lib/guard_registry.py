"""Audit the guard registry itself: tiers must be honest, commands must exist, docs must match."""

from __future__ import annotations

import json
import re
from pathlib import Path

REGISTRY_REL = "docs/architecture/guard-registry.json"
POLICY_REL = "docs/architecture/04-penjagaan-deterministik.md"
DRIFT_REL = ".agents/skills/repo-governance/scripts/check_repo_drift.py"
BEGIN, END = "<!-- guards:begin -->", "<!-- guards:end -->"
TIERS = ("pre-commit", "ci", "scheduled")
GUARD_PREFIXES = ("check:", "calendar:", "watch:", "skills:", "calm:", "guards:")


def render_table(registry: dict) -> str:
    out = ["| Guard | Tier | Jaringan | Jam | Perintah | Alasan |", "|---|---|:-:|:-:|---|---|"]
    order = {t: i for i, t in enumerate(TIERS)}
    for g in sorted(registry["guards"], key=lambda g: (order[g["tier"]], g["id"])):
        cond = f" (bersyarat: {g['conditional']})" if g.get("conditional") else ""
        out.append(
            f"| `{g['id']}`: {g['what']} | {g['tier']}{cond} | {'ya' if g['network'] else 'tidak'} | {'ya' if g['clock'] else 'tidak'} | `{g['command']}` | {g['rationale']} |"
        )
    return "\n".join(out)


def _block(text: str) -> str | None:
    if BEGIN not in text or END not in text:
        return None
    return text.split(BEGIN, 1)[1].split(END, 1)[0].strip("\n")


def sync_policy_doc(root: Path) -> bool:
    """Rewrite the generated table inside the policy doc. Returns True if the file changed."""
    registry = json.loads((root / REGISTRY_REL).read_text(encoding="utf-8"))
    path = root / POLICY_REL
    text = path.read_text(encoding="utf-8")
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    new = f"{head}{BEGIN}\n{render_table(registry)}\n{END}{tail}"
    if new != text:
        path.write_text(new, encoding="utf-8")
    return new != text


def audit_guard_registry(root: Path) -> dict:
    errors: list[str] = []
    path = root / REGISTRY_REL
    if not path.is_file():
        return {"errors": [], "warnings": [f"missing {REGISTRY_REL}"], "guards_checked": 0}
    try:
        registry = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return {"errors": [f"{REGISTRY_REL}: invalid JSON -> {exc}"], "warnings": [], "guards_checked": 0}

    pkg_path = root / "package.json"
    scripts = json.loads(pkg_path.read_text(encoding="utf-8")).get("scripts", {}) if pkg_path.is_file() else {}
    drift_src = (root / DRIFT_REL).read_text(encoding="utf-8") if (root / DRIFT_REL).is_file() else ""
    workflows = {p.name: p.read_text(encoding="utf-8") for p in (root / ".github" / "workflows").glob("*.yml")}
    seen: set[str] = set()
    referenced_scripts: set[str] = set()

    for g in registry.get("guards", []):
        gid = g.get("id", "<no-id>")
        if gid in seen:
            errors.append(f"{gid}: duplicate guard id")
        seen.add(gid)
        tier = g.get("tier")
        if tier not in TIERS:
            errors.append(f"{gid}: tier must be one of {TIERS}")
            continue
        if tier == "pre-commit" and (g.get("network") or g.get("clock")):
            errors.append(f"{gid}: a pre-commit guard must not depend on network or clock (move it to `scheduled`)")
        if tier == "scheduled" and not (g.get("network") or g.get("clock")):
            errors.append(f"{gid}: `scheduled` is for network- or clock-dependent guards (this one is deterministic, make it pre-commit or ci)")
        if not g.get("rationale"):
            errors.append(f"{gid}: rationale is required")
        kind, _, name = g.get("command", "").partition(":")
        if kind == "script":
            referenced_scripts.add(name)
            if name not in scripts:
                errors.append(f"{gid}: package.json has no script `{name}`")
        elif kind == "drift":
            if f'"{name}":' not in drift_src:
                errors.append(f"{gid}: check_repo_drift.py has no section `{name}`")
        elif kind == "hook":
            if not (root / ".githooks" / name).is_file():
                errors.append(f"{gid}: .githooks/{name} not found")
        else:
            errors.append(f"{gid}: command must start with script:, drift:, or hook:")
        if tier in ("ci", "scheduled"):
            wf = g.get("workflow")
            runs = False
            if kind == "script":
                py = re.search(r"([\w]+\.py)", scripts.get(name, ""))
                runs = bool(wf in workflows and (name in workflows[wf] or (py and py.group(1) in workflows[wf])))
            if not wf or wf not in workflows:
                errors.append(f"{gid}: tier {tier} needs `workflow` naming an existing .github/workflows file")
            elif kind == "script" and not runs:
                errors.append(f"{gid}: workflow {wf} does not run `{name}` (neither `bun run` nor its script file)")

    exempt = set(registry.get("non_guard_scripts", {}))
    for script in scripts:
        if script.startswith(GUARD_PREFIXES) and script not in referenced_scripts and script not in exempt:
            errors.append(f"package.json script `{script}` is neither a registered guard nor listed in non_guard_scripts")
    for script in exempt:
        if script not in scripts:
            errors.append(f"non_guard_scripts lists `{script}` which package.json does not define")

    policy = root / POLICY_REL
    if not policy.is_file():
        errors.append(f"missing {POLICY_REL}")
    else:
        block = _block(policy.read_text(encoding="utf-8"))
        if block is None:
            errors.append(f"{POLICY_REL} lacks the {BEGIN} ... {END} block")
        elif block.strip() != render_table(registry).strip():
            errors.append(f"{POLICY_REL} guard table is stale; run `bun run guards:docs`")
    return {"errors": errors, "warnings": [], "guards_checked": len(registry.get("guards", []))}
