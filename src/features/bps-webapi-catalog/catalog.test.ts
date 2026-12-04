import { describe, expect, test } from "bun:test";
import { fetchAll, redact, retryDelayMs } from "./client";
import { assertNoKey, buildCatalog, projectStatic } from "./project";

const KEY = "SECRETKEY1234567890";

function pagedFake(total: number, perPage: number) {
  const pages = Math.ceil(total / perPage);
  const seen: string[] = [];
  const fn = async (url: string) => {
    seen.push(url);
    const page = Number(/page\/(\d+)/.exec(url)![1]);
    const count = page < pages ? perPage : total - perPage * (pages - 1);
    const items = Array.from({ length: count }, (_, i) => ({ var_id: (page - 1) * perPage + i + 1, title: `v${page}-${i}` }));
    return new Response(JSON.stringify({ status: "OK", "data-availability": "available", data: [{ page, pages, total }, items] }), { status: 200 });
  };
  return { fn, seen };
}

describe("fetchAll", () => {
  test("collects every page in order, including concurrent chunks", async () => {
    const { fn, seen } = pagedFake(23, 5);
    const items = (await fetchAll("var", "6104", KEY, { fetchFn: fn })) as { var_id: number }[];
    expect(items.map((i) => i.var_id)).toEqual(Array.from({ length: 23 }, (_, i) => i + 1));
    expect(seen.length).toBe(5);
  });

  test("returns nothing when the domain has no data", async () => {
    const fn = async () => new Response(JSON.stringify({ status: "OK", "data-availability": "list-not-available" }), { status: 200 });
    expect(await fetchAll("var", "0000", KEY, { fetchFn: fn })).toEqual([]);
  });

  test("errors never contain the key", async () => {
    const boom = async (url: string) => {
      throw new Error(`connect failed ${url}`);
    };
    const err = await fetchAll("var", "6104", KEY, { fetchFn: boom }).catch((e: Error) => e.message);
    expect(String(err)).not.toContain(KEY);
    expect(String(err)).toContain("<key>");
    await expect(fetchAll("var", "6104", KEY, { fetchFn: async () => new Response("", { status: 403 }) })).rejects.toThrow("403");
    expect(redact(`a ${KEY} b ${KEY}`, KEY)).toBe("a <key> b <key>");
  });
});

describe("throttling", () => {
  test("backs off on 429, honours Retry-After, and gives up after the attempt limit", () => {
    expect(retryDelayMs(429, 1, null)).toBe(1500);
    expect(retryDelayMs(429, 3, null)).toBe(6000);
    expect(retryDelayMs(429, 1, "7")).toBe(7000);
    expect(retryDelayMs(503, 2, null)).toBe(3000);
    expect(retryDelayMs(403, 1, null)).toBeNull();
    expect(retryDelayMs(429, 6, null)).toBeNull();
  });

  test("retries a throttled page and then succeeds without leaking the key", async () => {
    let calls = 0;
    const waits: number[] = [];
    const fetchFn = async () => {
      calls++;
      if (calls <= 2) return new Response("", { status: 429, headers: { "retry-after": "1" } });
      return new Response(JSON.stringify({ "data-availability": "available", data: [{ page: 1, pages: 1, total: 1 }, [{ var_id: 1 }]] }), { status: 200 });
    };
    const items = await fetchAll("var", "6104", KEY, { fetchFn, sleep: async (ms) => void waits.push(ms) });
    expect(items).toHaveLength(1);
    expect(waits).toEqual([1000, 1000]);
  });

  test("a persistent 429 fails with a status-only message", async () => {
    const always = async () => new Response("", { status: 429 });
    await expect(fetchAll("var", "6104", KEY, { fetchFn: always, sleep: async () => {} })).rejects.toThrow("429");
  });
});

describe("projection and output safety", () => {
  test("drops signed download URLs and unknown fields", () => {
    const out = projectStatic({ table_id: 1, title: "t", subj_id: 2, subj: "s", updt_date: "2024-01-01", size: "1 MB", excel: "https://x/download.php?f=TOKEN", extra: "y" });
    expect(Object.keys(out)).toEqual(["table_id", "title", "subj_id", "subj", "updt_date", "size"]);
    expect(JSON.stringify(out)).not.toContain("TOKEN");
  });

  test("builds a deterministic catalog sorted by id", () => {
    const c = buildCatalog("6104", "2026-12-04", [{ var_id: 3, title: "c" }, { var_id: 1, title: "a" }], [{ table_id: 2 }], []);
    expect(c.var.map((v) => v.var_id)).toEqual([1, 3]);
    expect(c.counts).toEqual({ var: 2, statictable: 1, subject: 0 });
  });

  test("refuses to write output that contains the key", () => {
    expect(() => assertNoKey(`{"leak":"${KEY}"}`, KEY)).toThrow("refusing");
    expect(() => assertNoKey('{"ok":true}', KEY)).not.toThrow();
  });
});
