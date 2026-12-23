import type { EditorView } from "@codemirror/view";
import * as api from "#lib/ts/api";
import { isLatexPath } from "#lib/ts/document-language";
import { bibliographyPaths } from "#lib/ts/editor/labels/bibliography-paths";
import { applyEdits, type FileEdits, type LabelFile, type LabelPlace } from "#lib/ts/editor/labels/label-rename";
import { canHoldLabels } from "#lib/ts/editor/labels/label-search";
import type { LabelSource } from "#lib/ts/editor/labels/label-tools.svelte";
import { reviewSessionStore } from "#lib/ts/review/session";
import { syncAfterSave } from "#lib/ts/cloud-sync";
import { app, compile, setStatus } from "#lib/ts/state.svelte";
import { get } from "svelte/store";

async function readText(target: string, path: string): Promise<LabelFile | null> {
  const file = await api.readTargetFile(target, path).catch(() => null);
  return file?.is_text ? { path, text: file.content } : null;
}

async function labelFiles(): Promise<LabelFile[]> {
  const { target, activePath, editorContent } = app;
  if (!target) return [];
  const paths = target.standalone
    ? bibliographyPaths(editorContent, isLatexPath(activePath ?? ""))
    : target.files.filter((file) => !file.is_dir && canHoldLabels(file.path)).map((file) => file.path);
  const others = await Promise.all(paths.filter((path) => path !== activePath).map((path) => readText(target.path, path)));
  const active = activePath ? [{ path: activePath, text: editorContent }] : [];
  return [...active, ...others.filter((file) => file !== null)];
}

function canRename(): boolean {
  const role = get(reviewSessionStore)?.role;
  return !role || role === "owner" || role === "editor";
}

export function labelSource(currentView: () => EditorView | null, reveal: (place: LabelPlace) => void): LabelSource {
  async function save(changes: FileEdits[]) {
    const target = app.target?.path;
    if (!target) return;
    const active = changes.find((change) => change.path === app.activePath);
    const view = currentView();
    if (active && view?.state.doc.toString() !== active.before) throw new Error("The text changed. Try again.");
    for (const change of changes) {
      if (change !== active) await api.writeTargetFile(target, change.path, applyEdits(change.before, change.edits));
    }
    if (active && view) view.dispatch({ changes: active.edits, userEvent: "input.rename" });
    syncAfterSave();
    await compile();
  }

  return { path: () => app.activePath, files: labelFiles, canRename, reveal, save, notify: setStatus };
}
