import type { RecentItem } from "../recent";
import * as api from "../api";
import { showSpace } from "../cloud-spaces";
import { openCloudDrawing } from "../drawing/open.svelte";
import { app, downloadDocument, linkedDocument, linkedProject, openTarget } from "../state.svelte";
import { openCloudFile } from "./cloud-actions";

export async function loadLinkedItems() {
  app.linkedDocuments = await api.cloudLinkedDocuments().catch(() => app.linkedDocuments);
  app.linkedProjects = await api.cloudLinkedProjects().catch(() => app.linkedProjects);
}

export function linkedPath(item: RecentItem): string | null {
  if (item.kind === "file") return null;
  const linked = item.kind === "project" ? linkedProject(item.id) : linkedDocument(item.id);
  return linked?.path ?? null;
}

function spaceOf(item: RecentItem): string | null {
  return app.cloudSpaces.find((space) => space.id === item.owner_id)?.id ?? null;
}

export function canOpenRecent(item: RecentItem): boolean {
  return item.kind !== "file" || item.owner_id === app.account?.user_id || spaceOf(item) !== null;
}

export async function openRecent(item: RecentItem, cloneProject: (id: string, name: string) => void) {
  if (item.kind === "file") {
    const space = spaceOf(item);
    if (space !== app.cloudSpace) await showSpace(space);
    await openCloudFile(item.id, item.name);
    return;
  }
  if (item.language === "drawing") {
    const known = app.cloudDrawings.find((drawing) => drawing.id === item.id);
    openCloudDrawing(item.id, item.name, known?.role ?? "editor");
    return;
  }
  const path = linkedPath(item);
  if (path) await openTarget(path);
  else if (item.kind === "project") cloneProject(item.id, item.name);
  else await downloadDocument(item.id, item.name);
}
