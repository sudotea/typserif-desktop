import * as api from "#lib/ts/api";
import { app } from "#lib/ts/state.svelte";
import type { SnapshotFile } from "./project-versions";

export type ComparisonView = "text" | "pages";

function openTargetPath(): string {
  if (!app.target) throw new Error("Open the document first");
  return app.target.path;
}

export function pagesOfText(file: string, text: string): Promise<string[]> {
  const entrypoint = /\.(typ|tex)$/i.test(file) ? file : app.target?.entrypoint;
  return api.renderTargetPages(openTargetPath(), { entrypoint, overrides: { [file]: text } });
}

export function pagesOfSnapshot(files: SnapshotFile[], entrypoint?: string): Promise<string[]> {
  const snapshotPaths = new Set(files.map((file) => file.path));
  const texts = files.flatMap((file) => (file.text === null ? [] : [[file.path, file.text] as const]));
  const removed = (app.target?.files ?? []).filter((file) => file.is_text && !snapshotPaths.has(file.path)).map((file) => file.path);
  return api.renderTargetPages(openTargetPath(), { entrypoint, overrides: Object.fromEntries(texts), removed });
}
