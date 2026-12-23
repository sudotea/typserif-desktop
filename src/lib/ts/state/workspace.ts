import * as api from "../api";
import { app } from "./app.svelte";
import { clearMessages, setError } from "./messages";

export function breadcrumbs(): { name: string; path: string }[] {
  if (!app.currentDir) return [];
  const segments = app.currentDir.split("/");
  const shortcut = shortcutForPath(app.currentDir);
  return segments.map((name, index) => ({
    name: index === 0 && shortcut ? shortcut.name : name,
    path: segments.slice(0, index + 1).join("/"),
  }));
}

export function shortcutForPath(path: string): api.Shortcut | null {
  const root = path.split("/")[0];
  return app.shortcuts.find((shortcut) => shortcut.browse_path === root) ?? null;
}

export function displayPath(path: string) {
  const shortcut = shortcutForPath(path);
  return shortcut ? `${shortcut.path}${path.slice(shortcut.browse_path.length)}` : path;
}

export async function refreshShortcuts() {
  try {
    app.shortcuts = await api.listShortcuts();
  } catch (error) {
    setError(error);
  }
}

let lastBrowseRequest = 0;

export async function browseTo(path: string) {
  const request = ++lastBrowseRequest;
  try {
    const entries = await api.browseWorkspace(path);
    if (request !== lastBrowseRequest) return;
    app.entries = entries;
    app.currentDir = path;
    clearMessages();
  } catch (error) {
    if (request === lastBrowseRequest) setError(error);
  }
}

export async function refreshEntries() {
  await browseTo(app.currentDir);
}
