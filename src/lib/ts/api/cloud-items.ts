import { invoke } from "@tauri-apps/api/core";
import type { DocumentLanguage } from "../document-language";

export interface ProjectSummary {
  id: string;
  name: string;
  entrypoint: string;
  folder_id: string | null;
  role: string;
  updated_at: string;
}

export const getCloudCache = (key: string) =>
  invoke<string | null>("get_cloud_cache", { key });

export const saveCloudCache = (key: string, payload: string) =>
  invoke<void>("save_cloud_cache", { key, payload });

export const cloudListProjects = () =>
  invoke<ProjectSummary[]>("cloud_list_projects");

export interface CloudFolder {
  id: string;
  name: string;
  parent_id: string | null;
  color: string | null;
}

export interface CloudDocument {
  id: string;
  title: string;
  folder_id: string | null;
  role: string;
  updated_at: string;
  thumbnail_svg?: string | null;
}

export interface SharedItems {
  documents: CloudDocument[];
  projects: ProjectSummary[];
}

export const cloudListFolders = () =>
  invoke<CloudFolder[]>("cloud_list_folders");

export const cloudCreateFolder = (name: string, parentId?: string | null) =>
  invoke<CloudFolder>("cloud_create_folder", {
    name,
    parentId: parentId ?? null,
  });

export const cloudRenameFolder = (folderId: string, name: string) =>
  invoke<CloudFolder>("cloud_rename_folder", { folderId, name });

export const cloudMoveFolder = (folderId: string, parentId: string | null) =>
  invoke<CloudFolder>("cloud_move_folder", { folderId, parentId });

export const cloudDeleteFolder = (folderId: string) =>
  invoke<void>("cloud_delete_folder", { folderId });

export interface ConvertedFolder {
  id: string;
  name: string;
  folder_kept: boolean;
}

export const cloudTurnFolderIntoProject = (folderId: string) =>
  invoke<ConvertedFolder>("cloud_turn_folder_into_project", { folderId });

export const cloudSetFolderColor = (folderId: string, color: string | null) =>
  invoke<string | null>("cloud_set_folder_color", { folderId, color });

export const cloudListDocuments = (folderId?: string | null) =>
  invoke<CloudDocument[]>("cloud_list_documents", {
    folderId: folderId ?? null,
  });

export const cloudListShared = () => invoke<SharedItems>("cloud_list_shared");

export const cloudDeleteDocument = (documentId: string) =>
  invoke<void>("cloud_delete_document", { documentId });

export const cloudCreateDocument = (path: string, title: string) =>
  invoke<string>("cloud_create_document", { path, title });

export const cloudMoveDocument = (documentId: string, folderId: string | null) =>
  invoke<CloudDocument>("cloud_move_document", { documentId, folderId });

export interface DocumentContent {
  id: string;
  title: string;
  role: string;
  hash: string;
  content: string;
  language: string;
}

export const cloudNewDocument = (title: string, folderId: string | null, language: DocumentLanguage) =>
  invoke<DocumentContent>("cloud_new_document", {
    title,
    folderId,
    language,
  });

export const cloudCreateProject = (name: string, folderId: string | null, language: DocumentLanguage) =>
  invoke<ProjectSummary>("cloud_create_project", {
    name,
    folderId,
    language,
  });

export const cloudDeleteProject = (cloudProjectId: string) =>
  invoke<void>("cloud_delete_project", { cloudProjectId });

export const cloudMoveProject = (
  cloudProjectId: string,
  folderId: string | null,
) => invoke<ProjectSummary>("cloud_move_project", { cloudProjectId, folderId });
