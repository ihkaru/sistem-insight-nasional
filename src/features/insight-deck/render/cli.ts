import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildDeck, checkDeck, type DeckFs } from "./build.ts";

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");

function diskFs(root: string): DeckFs {
  return {
    read: (rel) => (existsSync(join(root, rel)) ? readFileSync(join(root, rel), "utf-8") : null),
    write: (rel, text) => {
      mkdirSync(dirname(join(root, rel)), { recursive: true });
      writeFileSync(join(root, rel), text);
    },
  };
}

function runBuild(): number {
  const written = buildDeck(diskFs(REPO_ROOT));
  for (const rel of written) console.log(`deck-html: ditulis ${rel}`);
  return 0;
}

function runCheck(): number {
  const result = checkDeck(diskFs(REPO_ROOT));
  if (!result.ok) {
    for (const problem of result.problems) console.error(`deck-html: ${problem}`);
    console.error("deck-html basi (jalankan bun run deck:build)");
    return 1;
  }
  console.log("deck-html: OK");
  return 0;
}

if (import.meta.main) {
  const command = process.argv[2];
  if (command === "build") process.exit(runBuild());
  else if (command === "check") process.exit(runCheck());
  else {
    console.error("Pemakaian: bun run src/features/insight-deck/render/cli.ts <build|check>");
    process.exit(2);
  }
}
