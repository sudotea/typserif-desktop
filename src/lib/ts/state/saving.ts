import * as api from "../api";
import { syncAfterSave } from "../cloud-sync";
import { rememberWritten, takeOutsideEdit } from "../outside-edits";
import { app } from "./app.svelte";
import { cancelScheduledCompile, compile } from "./live-compile";
import { setError } from "./messages";

export async function saveActiveFile() {
  if (!app.target || !app.activePath) return;
  const target = app.target.path;
  const file = app.activePath;
  try {
    await takeOutsideEdit();
    if (app.target?.path !== target || app.activePath !== file) return;
    const content = app.editorContent;
    await api.writeTargetFile(target, file, content);
    rememberWritten(target, file, content);
    if (app.activePath === file && app.editorContent === content) app.dirty = false;
    syncAfterSave();
  } catch (error) {
    setError(error);
  }
}

let autosaveTimer: ReturnType<typeof setTimeout> | null = null;
const COLLAB_AUTOSAVE_SECONDS = 5;

export function scheduleAutosave() {
  if (autosaveTimer) clearTimeout(autosaveTimer);

  const seconds = app.collabIntent
    ? Math.min(app.settings?.autosave_seconds || COLLAB_AUTOSAVE_SECONDS, COLLAB_AUTOSAVE_SECONDS)
    : (app.settings?.autosave_seconds ?? 0);
  if (seconds <= 0) return;

  autosaveTimer = setTimeout(() => {
    autosaveTimer = null;
    if (app.dirty) saveActiveFile();
  }, seconds * 1000);
}

export function cancelAutosave() {
  if (autosaveTimer) {
    clearTimeout(autosaveTimer);
    autosaveTimer = null;
  }
}

export async function saveAndCompile() {
  cancelScheduledCompile();
  cancelAutosave();
  await saveActiveFile();
  await compile();
}
