import * as api from "../api";
import { closeLiveSession, openLiveSession, syncBeforeOpening } from "../cloud-sync";
import { editorTabs } from "../editor/tabs.svelte";
import { library } from "../library.svelte";
import { recordOpenedTarget } from "../recent";
import { app } from "./app.svelte";
import { activeEntrypoint, cancelScheduledCompile, closeLivePreview, compile, keepEntrypoint, openLivePreview } from "./live-compile";
import { clearMessages, setError } from "./messages";
import { cancelAutosave, saveActiveFile } from "./saving";
import { refreshEntries } from "./workspace";

export async function openTarget(path: string) {
  try {
    const target = await api.targetInfo(path);
    app.target = target;
    api.cloudSetOpenItem(path).catch(() => {});
    library.opened({ path, kind: target.standalone ? "document" : "project" });
    recordOpenedTarget(path);
    app.view = "editor";
    app.activePath = null;
    app.editorContent = "";
    app.dirty = false;
    app.compiled = null;
    app.diagnostics = [];
    app.lspStatus = "off";
    openLivePreview(path);
    clearMessages();

    app.documentLink = target.standalone
      ? await api.cloudDocumentLink(path).catch(() => null)
      : null;

    await syncBeforeOpening();

    const savedFile = editorTabs.restore(path, target.files.filter((file) => !file.is_dir).map((file) => file.path));
    const preferred =
      target.files.find((file) => file.path === savedFile) ??
      target.files.find((file) => file.path === target.entrypoint) ??
      target.files.find((file) => /\.(typ|tex)$/i.test(file.path)) ??
      target.files[0];

    if (preferred) await openFile(preferred.path);
  } catch (error) {
    setError(error);
  }
}

export async function closeTarget() {
  cancelScheduledCompile();
  cancelAutosave();
  if (app.dirty) await saveActiveFile();
  closeLiveSession();
  closeLivePreview();
  app.view = "files";
  app.target = null;
  api.cloudSetOpenItem(null).catch(() => {});
  app.activePath = null;
  app.editorContent = "";
  app.compiled = null;
  app.diagnostics = [];
  app.lspStatus = "off";
  await refreshEntries();
}

export async function refreshTarget() {
  if (!app.target) return;
  const path = app.target.path;
  try {
    const target = await api.targetInfo(path);
    if (app.target?.path !== path) return;
    app.target = target;
    editorTabs.keepExisting(app.target.files.map((file) => file.path));
  } catch (error) {
    setError(error);
  }
}

export async function openFile(file: string, options: { keepPreview?: boolean } = {}) {
  if (!app.target) return;
  keepEntrypoint(options.keepPreview === true ? (activeEntrypoint() ?? app.target.entrypoint) : null);

  cancelScheduledCompile();
  cancelAutosave();

  if (app.dirty && app.activePath) await saveActiveFile();
  closeLiveSession();

  try {
    const payload = await api.readTargetFile(app.target.path, file);
    app.activePath = file;
    editorTabs.opened(file);
    app.editorContent = payload.is_text ? payload.content : "";
    app.dirty = false;
    if (payload.is_text) await compile();
    if (payload.is_text) await openLiveSession(file, app.editorContent);
  } catch (error) {
    setError(error);
  }
}

export async function closeTab(path: string) {
  const nextPath = editorTabs.close(path);
  if (path !== app.activePath) return;
  if (nextPath) {
    await openFile(nextPath);
    return;
  }
  cancelScheduledCompile();
  cancelAutosave();
  if (app.dirty) await saveActiveFile();
  closeLiveSession();
  app.activePath = null;
  app.editorContent = "";
}
