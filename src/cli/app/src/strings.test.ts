// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { describe, expect, it } from "vitest";
import { DEFAULT_STRINGS, loadStrings } from "./strings";

function docWith(json: string | null): Document {
  const doc = document.implementation.createHTMLDocument("t");
  if (json !== null) {
    const el = doc.createElement("script");
    el.id = "naked-time-strings";
    el.type = "application/json";
    el.textContent = json;
    doc.body.append(el);
  }
  return doc;
}

describe("loadStrings", () => {
  it("uses the defaults when the page has no strings", () => {
    expect(loadStrings(docWith(null))).toEqual(DEFAULT_STRINGS);
    expect(loadStrings(docWith("{}"))).toEqual(DEFAULT_STRINGS);
  });

  it("lets injected strings override the defaults", () => {
    const strings = loadStrings(docWith('{"start":"Démarrer"}'));
    expect(strings.start).toBe("Démarrer");
    expect(strings.complete).toBe(DEFAULT_STRINGS.complete);
  });

  it("falls back to the defaults on invalid JSON", () => {
    expect(loadStrings(docWith("not json"))).toEqual(DEFAULT_STRINGS);
  });
});
