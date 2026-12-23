import * as api from "#lib/ts/api";
import { pickFiles } from "#lib/ts/import";
import { app, compile, openFile, refreshTarget } from "#lib/ts/state.svelte";
import { isDataName } from "./data-file";
import { hasLinkedCopies, refreshLinkedCopies, type DataFileStore } from "./linked-copies";

interface OpenTarget {
  path: string;
  standalone: boolean;
}

export function workspaceDataFiles(target: OpenTarget): DataFileStore {
  const root = target.standalone ? target.path.split("/").slice(0, -1).join("/") : target.path;
  const workspacePath = (path: string) => (root ? `${root}/${path}` : path);

  return {
    place: target.standalone ? "this folder" : "this project",
    async list() {
      const resources = await api.listResources(target.path);
      return resources.filter((resource) => resource.scope === "project" && isDataName(resource.reference)).map((resource) => resource.reference);
    },
    read: (path) => api.readFileBytes(workspacePath(path)),
    async write(path, text) {
      await api.writeTargetFile(target.path, path, text);
      await refreshTarget();
    },
    async addFile() {
      const sources = await pickFiles("data");
      if (sources.length === 0) return null;
      const [added] = await api.importIntoTarget(target.path, sources);
      await refreshTarget();
      return added ?? null;
    },
  };
}

function usesLinkedCopies() {
  if (!app.target) return false;
  if (!app.target.standalone) return hasLinkedCopies(app.target.files.map((file) => file.path));
  return hasLinkedCopies(app.editorContent.match(/[^"\n]+\.csv/gi) ?? []);
}

let refreshing = false;

function usesDataFiles() {
  if (!app.target) return false;
  if (!app.target.standalone) return app.target.files.some((file) => isDataName(file.path));
  return /\.(csv|tsv)"/i.test(app.editorContent);
}

export async function followOutsideDataChanges() {
  if (app.view !== "editor" || !usesDataFiles()) return;
  const alreadyCompiled = await refreshOpenDataTables();
  if (!alreadyCompiled) await compile();
}

export async function refreshOpenDataTables(): Promise<boolean> {
  const target = app.target;
  if (!target || refreshing || !usesLinkedCopies()) return false;
  refreshing = true;
  const updated = await refreshLinkedCopies(workspaceDataFiles(target)).catch((): string[] => []);
  refreshing = false;
  if (updated.length === 0 || app.target?.path !== target.path) return false;
  if (app.activePath && updated.includes(app.activePath) && !app.dirty) await openFile(app.activePath);
  else await compile();
  return true;
}
