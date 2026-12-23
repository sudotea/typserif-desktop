import * as api from "#lib/ts/api";
import type { BrowseEntry } from "#lib/ts/api";
import { openLocalDrawing } from "#lib/ts/drawing/open.svelte";
import { isEditableTextPath } from "#lib/ts/editor/file-kind";
import { parseOutline } from "#lib/ts/editor/outline";
import type { PaletteAction, PaletteHeading } from "#lib/ts/editor/palette-items";
import { openLocalFile } from "#lib/ts/file-page.svelte";
import { loadInParallel } from "#lib/ts/load-in-parallel";
import { closePdfPage, openLocalPdf } from "#lib/ts/pdf-page.svelte";
import { app, closeTarget, openTarget } from "#lib/ts/state.svelte";
import { dialogs } from "./dialogs.svelte";

const HEADING_FILE = /\.(typ|tex|md|markdown)$/i;
const MAX_HEADING_FILES = 300;
const PARALLEL_READS = 8;

export async function targetHeadings(): Promise<PaletteHeading[]> {
  const { target, activePath, editorContent } = app;
  if (!target) return [];
  const paths = target.files.filter((file) => !file.is_dir && HEADING_FILE.test(file.path)).map((file) => file.path).slice(0, MAX_HEADING_FILES);
  const byFile = new Map<string, PaletteHeading[]>();
  await loadInParallel(
    paths,
    () => app.target?.path === target.path,
    async (path) => {
      const text = path === activePath ? editorContent : (await api.readTargetFile(target.path, path)).content;
      byFile.set(path, parseOutline(text, path).map((heading) => ({ file: path, ...heading })));
    },
    PARALLEL_READS,
  );
  const activeFirst = [...paths].sort((first, second) => Number(second === activePath) - Number(first === activePath));
  return activeFirst.flatMap((path) => byFile.get(path) ?? []);
}

export async function workspaceEntries(): Promise<BrowseEntry[]> {
  const openPath = app.view === "editor" ? app.target?.path : undefined;
  const entries = await api.searchEntries();
  return entries.filter((entry) => entry.kind !== "folder" && entry.path !== openPath && !(openPath && entry.path.startsWith(`${openPath}/`)));
}

export async function openWorkspaceEntry(entry: BrowseEntry) {
  if (app.view === "editor") await closeTarget();
  if (app.view === "pdf" && !(await closePdfPage())) return;
  if (entry.kind === "project" || entry.kind === "document" || isEditableTextPath(entry.path)) await openTarget(entry.path);
  else if (entry.kind === "drawing") openLocalDrawing(entry.path);
  else if (api.isPdfPath(entry.path)) openLocalPdf(entry.path);
  else if (api.isImagePath(entry.path)) dialogs.viewer = { paths: [entry.path], index: 0 };
  else openLocalFile(entry.path);
}

export function quickActions(): PaletteAction[] {
  const createActions: PaletteAction[] = [
    { id: "new-document", label: "New document", description: "In the current folder", icon: "ph:file-plus", keywords: ["create"], run: () => (dialogs.current = { kind: "new-document" }) },
    { id: "new-project", label: "New project", description: "In the current folder", icon: "ph:folder-simple-plus", keywords: ["create"], run: () => (dialogs.current = { kind: "new-project" }) },
  ];
  return [
    ...(app.view === "files" ? createActions : []),
    { id: "settings", label: "Settings", description: "Open the settings", icon: "ph:gear", keywords: ["preferences", "options"], run: () => (dialogs.current = { kind: "settings" }) },
    { id: "shortcuts", label: "Keyboard shortcuts", description: "Show all shortcuts", icon: "ph:keyboard", keywords: ["keys", "help"], run: () => (dialogs.current = { kind: "shortcuts" }) },
  ];
}
