import { describe, expect, it } from "bun:test";
import { tokenizeRichText } from "./rich-text";

describe("tokenizeRichText", () => {
  it("converts bare and backticked Google Drive URLs into safe link tokens", () => {
    const input =
      "Folder (`https://drive.google.com/drive/folders/1yN8e22Uk8whD8cbUHbCiEJc1DBjklVl`), dan https://sin.dvlpid.my.id/peta-jalan.";
    const tokens = tokenizeRichText(input);
    expect(tokens.some((t) => t.kind === "link" && t.href.includes("1yN8e22Uk8whD8cbUHbCiEJc1DBjklVl") && t.label === "drive.google.com/.../folders")).toBe(true);
    expect(tokens.some((t) => t.kind === "link" && t.href === "https://sin.dvlpid.my.id/peta-jalan")).toBe(true);
  });

  it("renders inline backtick terms as code tokens without stripping text", () => {
    const tokens = tokenizeRichText("Audit `public_dssd_tabel` selesai.");
    expect(tokens).toEqual([
      { kind: "text", value: "Audit " },
      { kind: "code", value: "public_dssd_tabel" },
      { kind: "text", value: " selesai." },
    ]);
  });

  it("handles empty strings cleanly", () => {
    expect(tokenizeRichText("")).toEqual([]);
  });
});
