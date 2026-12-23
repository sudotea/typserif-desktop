import assert from "node:assert/strict";
import { test } from "node:test";
import type { BrowseEntry } from "#lib/ts/api";
import { paletteItems, type PaletteSource } from "./palette-items";

function entry(path: string, modified: string): BrowseEntry {
  return { name: path, path, kind: "document", size: 0, modified, cloud_project_id: null, last_synced_at: null, child_count: 0, cloud_linked: false, sync_state: null, color: null };
}

const source: PaletteSource = {
  files: ["main.typ", "chapters/method.typ"],
  openTabs: ["chapters/method.typ"],
  headings: [{ file: "main.typ", title: "Method", depth: 1, offset: 12 }],
  entries: [entry("old.typ", "2026-01-01"), entry("method notes.typ", "2026-02-01")],
  actions: [{ id: "settings", label: "Settings", description: "", icon: "ph:gear", keywords: ["preferences"], run: () => {} }],
  commandsFor: () => [],
};

test("an empty search shows open tabs, files, then the latest documents", () => {
  assert.deepEqual(paletteItems(source, "").map((item) => item.id), ["chapters/method.typ", "main.typ", "method notes.typ", "old.typ"]);
});

test("a search covers files, headings and documents", () => {
  assert.deepEqual(new Set(paletteItems(source, "method").map((item) => item.kind)), new Set(["file", "heading", "entry"]));
});

test("a prefix narrows the search", () => {
  assert.deepEqual(paletteItems(source, "#meth").map((item) => item.kind), ["heading"]);
  assert.deepEqual(paletteItems(source, "/preferences").map((item) => item.id), ["settings"]);
});
