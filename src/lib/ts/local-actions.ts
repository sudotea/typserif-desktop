import * as api from "./api";
import type { BrowseEntry } from "./api";
import { isEditableTextPath } from "./editor/file-kind";
import { library } from "./library.svelte";
import type { MenuAction } from "./menu-actions";

export interface LocalHandlers {
  signedIn: boolean;
  open: (entry: BrowseEntry) => void;
  uploadProject: (entry: BrowseEntry) => void;
  saveDocument: (entry: BrowseEntry) => void;
  installPackage: (entry: BrowseEntry) => void;
  openGit: (entry: BrowseEntry) => void;
  turnIntoProject: (entry: BrowseEntry) => void;
  rename: (entry: BrowseEntry) => void;
  editTags: (entry: BrowseEntry) => void;
  remove: (entry: BrowseEntry) => void;
}

function openLabel(entry: BrowseEntry) {
  if (entry.kind === "project" || entry.kind === "document" || isEditableTextPath(entry.path)) return "Open in editor";
  if (entry.kind === "folder") return "Open";
  if (entry.kind === "drawing") return "Open drawing";
  if (api.isPdfPath(entry.path)) return "Open PDF";
  return api.isImagePath(entry.path) ? "Open image" : "Open";
}

export function localActions(entry: BrowseEntry, handlers: LocalHandlers): MenuAction[] {
  const actions: MenuAction[] = [];
  const isProject = entry.kind === "project";
  const label = openLabel(entry);

  if (label) {
    actions.push({ label, icon: "mdi:open-in-new", color: "text-green-500", run: () => handlers.open(entry) });
  }
  if (entry.kind !== "file" && entry.kind !== "drawing") {
    const starred = library.isStarred(entry.path);
    actions.push({
      label: starred ? "Remove star" : "Add star",
      icon: starred ? "mdi:star" : "mdi:star-outline",
      color: "text-amber-500",
      run: () => library.toggleStar({ path: entry.path, kind: entry.kind }),
    });
  }
  if (isProject && !entry.cloud_project_id && handlers.signedIn) {
    actions.push({ label: "Upload to cloud", icon: "mdi:cloud-upload-outline", color: "text-sky-500", run: () => handlers.uploadProject(entry) });
  }
  if (entry.kind === "document" && !entry.cloud_linked && handlers.signedIn) {
    actions.push({ label: "Save to cloud", icon: "mdi:cloud-upload-outline", color: "text-sky-500", run: () => handlers.saveDocument(entry) });
  }
  if (isProject) {
    actions.push(
      { label: "Install as @local package", icon: "mdi:package-variant-closed", color: "text-indigo-500", run: () => handlers.installPackage(entry) },
      { label: "Git sync", icon: "mdi:git", color: "text-orange-500", run: () => handlers.openGit(entry) },
    );
  }
  if (entry.kind === "folder") {
    actions.push({ label: "Turn into a project", icon: "mdi:folder-star", color: "text-indigo-500", run: () => handlers.turnIntoProject(entry) });
  }
  actions.push(
    { label: "Tags", icon: "mdi:tag-multiple-outline", color: "text-pink-500", run: () => handlers.editTags(entry) },
    { label: "Rename", icon: "mdi:pencil-outline", color: "text-yellow-500", run: () => handlers.rename(entry) },
    { label: "Delete", icon: "mdi:trash-can-outline", danger: true, run: () => handlers.remove(entry) },
  );
  return actions;
}
