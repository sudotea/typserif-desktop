import { activeAccountKey } from "#lib/ts/active-account";
import * as api from "#lib/ts/api";
import { app, refreshCloud, setError } from "#lib/ts/state.svelte";
import { showToast } from "#lib/ts/toasts.svelte";
import { dialogs, type Dialog } from "./dialogs.svelte";

export type DeletableKind = "document" | "project" | "folder" | "file";

const retentionBySpace = new Map<string, number>();

function spaceKey() {
  return `${activeAccountKey()}:${app.cloudSpace ?? "personal"}`;
}

export async function trashKeepsItems() {
  const key = spaceKey();
  if (!retentionBySpace.has(key)) {
    const days = await api.cloudTrash().then((listing) => listing.retention_days, () => 0);
    retentionBySpace.set(key, days);
  }
  return retentionBySpace.get(key) !== 0;
}

function itemName(kind: DeletableKind, id: string) {
  if (kind === "project") return app.cloudProjects.find((project) => project.id === id)?.name;
  if (kind === "folder") return app.cloudFolders.find((folder) => folder.id === id)?.name;
  if (kind === "file") return app.cloudFiles.find((file) => file.id === id)?.name;
  return [...app.cloudDocuments, ...app.cloudDrawings].find((document) => document.id === id)?.title;
}

export function deleteNow(kind: DeletableKind, id: string) {
  if (kind === "project") return api.cloudDeleteProject(id);
  if (kind === "folder") return api.cloudDeleteFolder(id);
  if (kind === "file") return api.cloudDeleteFile(id);
  return api.cloudDeleteDocument(id);
}

export async function restoreItems(items: { kind: DeletableKind; id: string }[]) {
  const listing = await api.cloudTrash();
  let missing = 0;
  for (const { kind, id } of items) {
    const entry = listing.items.find((item) => item.kind === kind && item.item_id === id);
    if (entry) await api.cloudRestoreTrashEntry(entry.id);
    else missing += 1;
  }
  await refreshCloud();
  if (missing > 0) throw new Error(items.length === 1 ? "It is no longer in the trash." : `${missing} of ${items.length} items are no longer in the trash.`);
}

export async function requestCloudDelete(kind: DeletableKind, id: string, confirmDialog: Dialog) {
  if (!(await trashKeepsItems())) {
    dialogs.current = confirmDialog;
    return;
  }
  const name = itemName(kind, id) ?? "The item";
  try {
    await deleteNow(kind, id);
    await refreshCloud();
    showToast({ message: `'${name}' moved to the trash`, actionLabel: "Undo", action: () => restoreItems([{ kind, id }]) });
  } catch (error) {
    setError(error);
  }
}
