import type { EditorView } from "@codemirror/view";
import { get } from "svelte/store";
import * as api from "#lib/ts/api";
import type { FileVersion } from "#lib/ts/api";
import { app, compile, refreshTarget, saveActiveFile } from "#lib/ts/state.svelte";
import { syncAfterSave } from "#lib/ts/cloud-sync";
import { reviewSessionStore } from "./session";
import type { VersionSummary } from "./versions";

export function toSummary(version: FileVersion): VersionSummary {
  return { ...version, id: String(version.id), author: null, editors: [] };
}

export function canRestoreFiles(): boolean {
  const role = get(reviewSessionStore)?.role;
  return !role || role === "owner" || role === "editor";
}

export async function currentFileText(file: string): Promise<string | null> {
  if (!app.target) return null;
  if (file === app.activePath) return app.editorContent;
  const payload = await api.readTargetFile(app.target.path, file).catch(() => null);
  return payload?.is_text ? payload.content : null;
}

async function restoreOpenFile(view: EditorView, target: string, file: string, text: string) {
  if (app.dirty) await saveActiveFile();
  if (app.dirty) throw new Error("The open file could not be saved, so nothing was restored");
  await api.saveFileVersion(target, file, view.state.doc.toString(), false);
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text }, userEvent: "input.restore" });
  await saveActiveFile();
}

export async function restoreFileVersion(view: EditorView | null, file: string, text: string) {
  const target = app.target?.path;
  if (!target) return;
  const current = await currentFileText(file);
  if (current === text) return;
  if (file === app.activePath) {
    if (!view) throw new Error("The editor is not ready. Try again.");
    await restoreOpenFile(view, target, file, text);
  } else {
    if (current !== null) await api.saveFileVersion(target, file, current, false);
    await api.writeTargetFile(target, file, text);
    syncAfterSave();
    await refreshTarget();
  }
  await api.saveFileVersion(target, file, text, true);
  await compile();
}
