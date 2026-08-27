import { describe, expect, it } from "vitest";
import { tools } from "./tools";
import { contextHelp, optionHelp, toolHelp, type LocalHelp } from "./pixieHelp";

const expectCompleteTranslations = (entries: Record<string, LocalHelp>) => {
  Object.entries(entries).forEach(([id, copy]) => {
    expect(copy.zh.trim(), `${id} is missing Traditional Chinese help`).not.toBe("");
    expect(copy.en.trim(), `${id} is missing English help`).not.toBe("");
    expect(copy.ja.trim(), `${id} is missing Japanese help`).not.toBe("");
  });
};

describe("PIXIE local help", () => {
  it("covers every application tool exactly once", () => {
    const toolIds = tools.map((tool) => tool.id).sort();
    expect(Object.keys(toolHelp).sort()).toEqual(toolIds);
    expectCompleteTranslations(toolHelp);
  });

  it("has complete translations for option and Smart Montage guidance", () => {
    expectCompleteTranslations(optionHelp);
    expectCompleteTranslations(contextHelp);
  });
});
