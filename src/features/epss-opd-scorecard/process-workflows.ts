import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export interface DecisionPointSpec {
  id: string;
  title: string;
  window: string;
  forum: string;
  decision_owner_entity_id: string;
  supporting_entity_ids: string[];
  actionable_levers: string[];
  required_evidence: string[];
}

export interface BusinessProcessSpec {
  id: string;
  title: string;
  category: string;
  cycle: string;
  upstream_inputs: string[];
  decision_points: DecisionPointSpec[];
  legal_basis: string[];
  linked_epss_codes: string[];
  linked_routes: string[];
  known_context_gaps: string[];
}

export interface BusinessProcessCatalogValidation {
  catalogId: string;
  workflowCount: number;
  decisionPointCount: number;
  validatedEntityIds: number;
  validatedEpssCodes: number;
  workflows: BusinessProcessSpec[];
}

function collectEntityIds(node: unknown, out: Set<string>): void {
  if (Array.isArray(node)) {
    for (const item of node) {
      collectEntityIds(item, out);
    }
    return;
  }
  if (node !== null && typeof node === "object") {
    const obj = node as Record<string, unknown>;
    if (typeof obj.entity_id === "string") {
      out.add(obj.entity_id);
    }
    for (const val of Object.values(obj)) {
      collectEntityIds(val, out);
    }
  }
}

export function loadAndValidateBusinessProcesses(
  repoRoot: string = process.cwd(),
): BusinessProcessCatalogValidation {
  const procRaw = readFileSync(
    resolve(repoRoot, "architecture/processes/mempawah-decision-workflows.json"),
    "utf8",
  );
  const procJson = JSON.parse(procRaw) as {
    catalog_id: string;
    workflows: BusinessProcessSpec[];
  };

  const actorRaw = readFileSync(
    resolve(repoRoot, "docs/references/00-index/actor-registry.json"),
    "utf8",
  );
  const actorIds = new Set<string>();
  collectEntityIds(JSON.parse(actorRaw), actorIds);

  const oscalRaw = readFileSync(
    resolve(repoRoot, "architecture/governance/epss-uu28-oscal-catalog.json"),
    "utf8",
  );
  const oscalJson = JSON.parse(oscalRaw) as {
    catalog: {
      groups: Array<{
        controls: Array<{ props?: Array<{ name: string; value: string }> }>;
      }>;
    };
  };
  const validEpssCodes = new Set<string>();
  for (const group of oscalJson.catalog.groups) {
    for (const ctrl of group.controls) {
      for (const prop of ctrl.props ?? []) {
        if (prop.name === "epss-code" && prop.value) {
          validEpssCodes.add(prop.value);
        }
      }
    }
  }

  let decisionPointCount = 0;
  const seenEpss = new Set<string>();

  for (const wf of procJson.workflows) {
    if (!wf.upstream_inputs.length) {
      throw new Error(`Workflow ${wf.id} missing upstream_inputs`);
    }
    if (!wf.decision_points.length) {
      throw new Error(`Workflow ${wf.id} missing decision_points`);
    }
    if (!wf.known_context_gaps.length) {
      throw new Error(`Workflow ${wf.id} missing known_context_gaps`);
    }
    if (!wf.linked_routes.length) {
      throw new Error(`Workflow ${wf.id} missing linked_routes`);
    }

    for (const dp of wf.decision_points) {
      decisionPointCount += 1;
      if (!actorIds.has(dp.decision_owner_entity_id)) {
        throw new Error(
          `Workflow ${wf.id} (${dp.id}) unknown decision_owner_entity_id: ${dp.decision_owner_entity_id}`,
        );
      }
      for (const sup of dp.supporting_entity_ids) {
        if (!actorIds.has(sup)) {
          throw new Error(`Workflow ${wf.id} (${dp.id}) unknown supporting_entity_id: ${sup}`);
        }
      }
    }

    for (const code of wf.linked_epss_codes) {
      if (!validEpssCodes.has(code)) {
        throw new Error(`Workflow ${wf.id} unknown EPSS code: ${code}`);
      }
      seenEpss.add(code);
    }
  }

  return {
    catalogId: procJson.catalog_id,
    workflowCount: procJson.workflows.length,
    decisionPointCount,
    validatedEntityIds: actorIds.size,
    validatedEpssCodes: seenEpss.size,
    workflows: procJson.workflows,
  };
}
