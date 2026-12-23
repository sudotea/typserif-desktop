import { invoke } from "@tauri-apps/api/core";

export interface FileEntry {
  path: string;
  name: string;
  is_dir: boolean;
  is_text: boolean;
  size: number;
}

export interface FilePayload {
  path: string;
  is_text: boolean;
  content: string;
}

export interface TargetInfo {
  path: string;
  entrypoint: string;
  standalone: boolean;
  is_project: boolean;
  cloud_project_id: string | null;
  files: FileEntry[];
}

export const targetInfo = (path: string) =>
  invoke<TargetInfo>("target_info", { path });

export const readTargetFile = (path: string, file: string) =>
  invoke<FilePayload>("read_target_file", { path, file });

export const writeTargetFile = (path: string, file: string, content: string) =>
  invoke<void>("write_target_file", { path, file, content });

export interface FileVersion {
  id: number;
  kind: "auto" | "original" | "manual" | "restore";
  label: string | null;
  created_at: string;
  updated_at: string | null;
}

export const fileVersions = (path: string, file: string) => invoke<FileVersion[]>("file_versions", { path, file });

export const filesWithHistory = (path: string) =>
  invoke<{ path: string; exists: boolean }[]>("files_with_history", { path });

export const fileVersionText = (id: number) => invoke<string>("file_version_text", { id });

export const saveFileVersion = (path: string, file: string, content: string, restored: boolean) =>
  invoke<void>("save_file_version", { path, file, content, restored });

export const nameFileVersion = (id: number, label: string) => invoke<void>("name_file_version", { id, label });

export const writeTargetBytes = (path: string, file: string, data: string) =>
  invoke<string>("write_target_bytes", { path, file, data });

export const mergeTexts = (base: string, local: string, other: string) =>
  invoke<string | null>("merge_texts", { base, local, other });

export const setTargetEntrypoint = (path: string, entrypoint: string) =>
  invoke<void>("set_target_entrypoint", { path, entrypoint });

export const renameTargetEntry = (path: string, from: string, to: string) =>
  invoke<string>("rename_target_entry", { path, from, to });

export const deleteTargetEntries = (path: string, files: string[]) =>
  invoke<string>("delete_target_entries", { path, files });

export const importIntoTarget = (path: string, sources: string[]) =>
  invoke<string[]>("import_into_target", { path, sources });
