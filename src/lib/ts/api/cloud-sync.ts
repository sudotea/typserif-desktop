import { invoke } from "@tauri-apps/api/core";

export interface Conflict {
  path: string;
  local_text: string;
  remote_text: string;
  merged_text: string;
  server_hash: string;
  auto_merged: boolean;
  binary: boolean;
}

export interface SyncReport {
  pushed: string[];
  pulled: string[];
  deleted_local: string[];
  deleted_remote: string[];
  merged: string[];
  conflicts: Conflict[];
}

export interface Resolution {
  path: string;
  content: string;
  server_hash: string;
}

export interface BackgroundSyncResult {
  path: string;
  conflicts: number;
}

export const cloudSetOpenItem = (path: string | null) =>
  invoke<void>("cloud_set_open_item", { path });

export interface DeviceEvent {
  kind: "project" | "document" | "structure";
  project_id: string | null;
  document_id: string | null;
}

export interface DocumentLink {
  document_id: string;
  base_hash: string;
  role: string;
  base_content: string;
}

export const cloudDownloadDocument = (documentId: string, parent: string) =>
  invoke<string>("cloud_download_document", { documentId, parent });

export const cloudSyncDocument = (path: string) =>
  invoke<SyncReport>("cloud_sync_document", { path });

export const cloudRoomId = (path: string, file: string) =>
  invoke<string | null>("cloud_room_id", { path, file });

export const cloudResolveDocument = (
  path: string,
  content: string,
  serverHash: string,
) => invoke<void>("cloud_resolve_document", { path, content, serverHash });

export interface LinkedDocument {
  path: string;
  document_id: string;
  synced_at: string | null;
  sync_state: "synced" | "pending" | null;
}

export interface LinkedProject {
  path: string;
  cloud_project_id: string;
  synced_at: string | null;
  sync_state: "synced" | "pending" | null;
}

export const cloudLinkedDocuments = () =>
  invoke<LinkedDocument[]>("cloud_linked_documents");

export const cloudLinkedProjects = () =>
  invoke<LinkedProject[]>("cloud_linked_projects");

export const cloudDocumentLink = (path: string) =>
  invoke<DocumentLink | null>("cloud_document_link", { path });

export const cloudUnlinkDocument = (path: string) =>
  invoke<void>("cloud_unlink_document", { path });

export const cloudCloneProject = (
  cloudProjectId: string,
  projectName: string,
  parent: string,
) => invoke<SyncReport>("cloud_clone_project", { cloudProjectId, projectName, parent });

export const cloudLinkProject = (project: string, cloudProjectId?: string) =>
  invoke<SyncReport>("cloud_link_project", {
    project,
    cloudProjectId: cloudProjectId ?? null,
  });

export const cloudUnlinkProject = (project: string) =>
  invoke<void>("cloud_unlink_project", { project });

export const cloudPush = (project: string) =>
  invoke<SyncReport>("cloud_push", { project });

export const cloudPull = (project: string) =>
  invoke<SyncReport>("cloud_pull", { project });

export const cloudSync = (project: string) =>
  invoke<SyncReport>("cloud_sync", { project });

export const cloudResolveConflicts = (
  project: string,
  resolutions: Resolution[],
) => invoke<SyncReport>("cloud_resolve_conflicts", { project, resolutions });
