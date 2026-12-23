import { showAccountLook } from "../account-look";
import * as api from "../api";
import type { CloudDocument, CloudFile, CloudFolder, ProjectSummary } from "../api";
import { clearCloudSpaces, refreshCloudSpaces } from "../cloud-spaces";
import { listCloudDrawings } from "../drawing/cloud";
import { app } from "./app.svelte";
import { setError } from "./messages";
import { refreshServerFeatures, serverHas } from "./server-features";

async function loadCloudDrawings(folder: string | null | "shared"): Promise<CloudDocument[]> {
  if (app.serverFeatures.length === 0) await refreshServerFeatures();
  return serverHas("drawings") ? listCloudDrawings(folder) : [];
}

export async function refreshAccount() {
  try {
    const account = await api.cloudAccount();
    if (account) await refreshServerFeatures();
    app.account = account;
    if (account) {
      void showAccountLook();
      await refreshCloudSpaces();
      await refreshCloudProjects();
    } else {
      app.cloudProjects = [];
      await clearCloudSpaces();
      app.scope = "local";
    }
  } catch {
    app.account = null;
    app.scope = "local";
  }
}

export async function refreshCloudProjects() {
  try {
    app.cloudProjects = await api.cloudListProjects();
  } catch (error) {
    setError(error);
  }
}

interface CloudSnapshot {
  folders: CloudFolder[];
  documents: CloudDocument[];
  drawings?: CloudDocument[];
  projects: ProjectSummary[];
  files: CloudFile[];
}

function cloudCacheKey() {
  return `cloud:${app.settings?.server_url ?? ""}:${app.account?.email ?? ""}:${app.cloudSpace ?? "personal"}:${app.cloudFolder ?? "root"}`;
}

function applyCloudSnapshot(snapshot: CloudSnapshot) {
  app.cloudDrawings = Array.isArray(snapshot.drawings) ? snapshot.drawings : [];
  if (app.cloudFolder === "shared") {
    app.cloudDocuments = snapshot.documents;
    app.cloudProjects = snapshot.projects;
    app.cloudFolders = [];
    app.cloudFiles = [];
  } else {
    app.cloudFolderTree = snapshot.folders;
    app.cloudFolders = snapshot.folders.filter(
      (folder) => (folder.parent_id ?? null) === app.cloudFolder,
    );
    app.cloudDocuments = snapshot.documents;
    app.cloudProjects = snapshot.projects.filter(
      (project) =>
        project.role !== "owner" ||
        (project.folder_id ?? null) === app.cloudFolder,
    );
    app.cloudFiles = snapshot.files;
  }
}

async function loadCloudSnapshot(folder: string | null | "shared"): Promise<CloudSnapshot> {
  if (folder === "shared") {
    const [shared, drawings] = await Promise.all([api.cloudListShared(), loadCloudDrawings("shared")]);
    return { folders: [], documents: shared.documents, drawings, projects: shared.projects, files: [] };
  }
  const [folders, documents, projects, files, drawings] = await Promise.all([
    api.cloudListFolders(),
    api.cloudListDocuments(folder),
    api.cloudListProjects(),
    api.cloudListFiles(folder),
    loadCloudDrawings(folder),
  ]);
  return { folders, documents, drawings, projects, files };
}

async function savedCloudSnapshot(cacheKey: string): Promise<CloudSnapshot | null> {
  try {
    const saved = await api.getCloudCache(cacheKey);
    return saved ? JSON.parse(saved) : null;
  } catch {
    return null;
  }
}

async function loadLinkedItems(isLatest: () => boolean) {
  const [documents, projects] = await Promise.all([
    api.cloudLinkedDocuments().catch(() => []),
    api.cloudLinkedProjects().catch(() => []),
  ]);
  if (!isLatest()) return;
  app.linkedDocuments = documents;
  app.linkedProjects = projects;
}

let lastCloudRequest = 0;
let shownCloudKey: string | null = null;

export async function refreshCloud() {
  if (!app.account) return;

  const request = ++lastCloudRequest;
  const isLatest = () => request === lastCloudRequest;
  const cacheKey = cloudCacheKey();
  app.cloudLoading = true;

  const linkedItems = loadLinkedItems(isLatest);
  const loading = loadCloudSnapshot(app.cloudFolder).then(
    (snapshot) => ({ snapshot, error: null }),
    (error: unknown) => ({ snapshot: null, error }),
  );

  if (shownCloudKey !== cacheKey) {
    const saved = await savedCloudSnapshot(cacheKey);
    if (saved && isLatest()) {
      applyCloudSnapshot(saved);
      shownCloudKey = cacheKey;
    }
  }

  const { snapshot, error } = await loading;
  await linkedItems;
  if (!isLatest()) return;

  if (snapshot) {
    applyCloudSnapshot(snapshot);
    shownCloudKey = cacheKey;
    app.cloudOffline = false;
    api.saveCloudCache(cacheKey, JSON.stringify(snapshot)).catch(() => {});
  } else if (shownCloudKey === cacheKey) {
    app.cloudOffline = true;
  } else {
    setError(error);
  }
  app.cloudLoading = false;
}

export function cloudBreadcrumbs(): CloudFolder[] {
  if (app.cloudFolder === "shared" || app.cloudFolder === null) return [];

  const byId = new Map(app.cloudFolderTree.map((folder) => [folder.id, folder]));
  const trail: CloudFolder[] = [];

  let current = byId.get(app.cloudFolder);
  while (current) {
    trail.unshift(current);
    current = current.parent_id ? byId.get(current.parent_id) : undefined;
  }

  return trail;
}

export async function openCloudFolder(id: string | null | "shared") {
  app.cloudFolder = id;
  await refreshCloud();
}
