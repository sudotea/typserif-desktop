import * as api from "./api";
import { describeItems, reportFailures, runForEach } from "./bulk";
import type { CloudEntry } from "./cloud-entries";
import { cloudStars, type StarKind } from "./cloud-stars.svelte";
import { deleteNow, restoreItems, type DeletableKind } from "./page/cloud-delete";
import { app, refreshCloud } from "./state.svelte";
import { showToast } from "./toasts.svelte";

export function isOwned(entry: CloudEntry) {
  return entry.role === null || entry.role === "owner";
}

export function isStarrable(entry: CloudEntry) {
  return entry.kind !== "folder" && entry.kind !== "file";
}

function starKind(entry: CloudEntry): StarKind {
  return entry.kind === "project" ? "project" : "document";
}

function deletableKind(entry: CloudEntry): DeletableKind {
  return entry.kind === "drawing" ? "document" : entry.kind;
}

export function allStarred(entries: CloudEntry[]) {
  const starrable = entries.filter(isStarrable);
  return starrable.length > 0 && starrable.every((entry) => cloudStars.has(starKind(entry), entry.id));
}

export async function setStarred(entries: CloudEntry[], starred: boolean) {
  const changed = entries.filter((entry) => isStarrable(entry) && cloudStars.has(starKind(entry), entry.id) !== starred);
  const failures = await runForEach(changed, (entry) => api.cloudSetStar(starKind(entry), entry.id, starred));
  await cloudStars.refresh();
  reportFailures(failures, "changed");
}

function folderChain(folderId: string | null) {
  const parents = new Map(app.cloudFolderTree.map((folder) => [folder.id, folder.parent_id]));
  const chain: string[] = [];
  let current = folderId;
  while (current && !chain.includes(current)) {
    chain.push(current);
    current = parents.get(current) ?? null;
  }
  return chain;
}

export function canMoveInto(entries: CloudEntry[], folderId: string | null) {
  const chain = folderChain(folderId);
  return entries.some(isOwned) && !entries.some((entry) => entry.kind === "folder" && chain.includes(entry.id));
}

function withoutNested(entries: CloudEntry[]) {
  const folderIds = new Set(entries.filter((entry) => entry.kind === "folder").map((entry) => entry.id));
  return entries.filter((entry) => !folderChain(entry.folderId).some((id) => folderIds.has(id)));
}

function moveToFolder(entry: CloudEntry, folderId: string | null) {
  if (entry.kind === "folder") return api.cloudMoveFolder(entry.id, folderId);
  if (entry.kind === "project") return api.cloudMoveProject(entry.id, folderId);
  if (entry.kind === "file") return api.cloudMoveFile(entry.id, folderId);
  return api.cloudMoveDocument(entry.id, folderId);
}

export async function moveEntries(entries: CloudEntry[], folderId: string | null) {
  const movable = withoutNested(entries.filter(isOwned)).filter((entry) => entry.folderId !== folderId);
  const moved: CloudEntry[] = [];
  const failures = await runForEach(movable, async (entry) => {
    await moveToFolder(entry, folderId);
    moved.push(entry);
  });
  await refreshCloud();
  reportFailures(failures, "moved");
  if (moved.length === 0) return;

  showToast({
    message: `${describeItems(moved)} moved`,
    actionLabel: "Undo",
    action: async () => {
      const undoFailures = await runForEach(moved, (entry) => moveToFolder(entry, entry.folderId));
      await refreshCloud();
      reportFailures(undoFailures, "moved back");
    },
  });
}

export async function deleteEntries(entries: CloudEntry[], canUndo: boolean) {
  const deleted: CloudEntry[] = [];
  const failures = await runForEach(withoutNested(entries.filter(isOwned)), async (entry) => {
    await deleteNow(deletableKind(entry), entry.id);
    deleted.push(entry);
  });
  await refreshCloud();
  reportFailures(failures, "deleted");
  if (!canUndo || deleted.length === 0) return;

  showToast({
    message: `${describeItems(deleted)} moved to the trash`,
    actionLabel: "Undo",
    action: () => restoreItems(deleted.map((entry) => ({ kind: deletableKind(entry), id: entry.id }))),
  });
}
