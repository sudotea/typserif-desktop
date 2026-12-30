import { invoke } from "@tauri-apps/api/core";
import type { DocumentLanguage } from "../document-language";

export type EntryKind = "folder" | "project" | "document" | "drawing" | "file";

export interface BrowseEntry {
  name: string;
  path: string;
  kind: EntryKind;
  size: number;
  modified: string | null;
  cloud_project_id: string | null;
  last_synced_at: string | null;
  child_count: number;
  cloud_linked: boolean;
  sync_state: "synced" | "pending" | null;
  color: string | null;
}

export const setFolderColor = (path: string, color: string | null) =>
  invoke<void>("set_folder_color", { path, color });

export interface Shortcut {
  id: string;
  name: string;
  path: string;
  browse_path: string;
  available: boolean;
}

export const listShortcuts = () => invoke<Shortcut[]>("list_shortcuts");

export const addShortcut = (path: string) => invoke<Shortcut>("add_shortcut", { path });

export const removeShortcut = (id: string) => invoke<void>("remove_shortcut", { id });

export const browseWorkspace = (path: string) =>
  invoke<BrowseEntry[]>("browse_workspace", { path });

export const createFolderEntry = (parent: string, name: string) =>
  invoke<string>("create_folder_entry", { parent, name });

export const createDocumentEntry = (parent: string, name: string, language: DocumentLanguage | "markdown") =>
  invoke<string>("create_document_entry", { parent, name, language });

export const createProjectEntry = (parent: string, name: string, language: DocumentLanguage) =>
  invoke<string>("create_project_entry", { parent, name, language });

export const importDocumentProject = (parent: string, source: string, language: DocumentLanguage) =>
  invoke<string>("import_document_project", { parent, source, language });

export const importZipProject = (parent: string, source: string) =>
  invoke<string>("import_zip_project", { parent, source });

export const renameEntry = (path: string, newName: string) =>
  invoke<string>("rename_entry", { path, newName });

export const turnFolderIntoProject = (path: string) =>
  invoke<void>("turn_folder_into_project", { path });

export const deleteEntry = (path: string) =>
  invoke<void>("delete_entry", { path });

export interface TextMatch {
  target: string;
  file: string | null;
  snippet: string;
  match_count: number;
}

export const searchEntries = (folder: string | null = null) =>
  invoke<BrowseEntry[]>("search_entries", { folder });

export const searchText = (folder: string | null, query: string) =>
  invoke<TextMatch[]>("search_text", { folder, query });

export interface FileMatch {
  file: string;
  line: string;
  line_number: number;
  offset: number;
}

export const findInFiles = (path: string, query: string) =>
  invoke<FileMatch[]>("find_in_files", { path, query });

export const moveEntry = (path: string, destination: string) =>
  invoke<string>("move_entry", { path, destination });

export const duplicateEntry = (path: string) =>
  invoke<string>("duplicate_entry", { path });

export const absolutePath = (path: string) =>
  invoke<string>("absolute_path", { path });

export const uploadEntry = (
  parent: string,
  name: string,
  base64Content: string,
) => invoke<string>("upload_entry", { parent, name, base64Content });

export const importDropped = (parent: string, sources: string[]) =>
  invoke<string[]>("import_dropped", { parent, sources });

export const importIntoFolder = (parent: string, sources: string[]) =>
  invoke<string[]>("import_into_folder", { parent, sources });
