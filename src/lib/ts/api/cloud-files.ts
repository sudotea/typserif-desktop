import { invoke } from "@tauri-apps/api/core";

export interface CloudFile {
  id: string;
  name: string;
  mime_type: string;
  folder_id: string | null;
  created_at: string;
}

export const cloudListFiles = (folderId?: string | null) =>
  invoke<CloudFile[]>("cloud_list_files", { folderId: folderId ?? null });

export const cloudImageData = (fileId: string) => invoke<string>("cloud_image_data", { fileId });

export const cloudDownloadFile = (fileId: string) =>
  invoke<string>("cloud_download_file", { fileId });

export const cloudReadFile = (fileId: string) =>
  invoke<{ content: string; version: string }>("cloud_read_file", { fileId });

export const cloudReplaceFile = (fileId: string, content: string, version: string) =>
  invoke<string | null>("cloud_replace_file", { fileId, content, version });

export const cloudDeleteFile = (fileId: string) =>
  invoke<void>("cloud_delete_file", { fileId });

export const cloudUploadFile = (path: string, folderId?: string | null) =>
  invoke<CloudFile>("cloud_upload_file", { path, folderId: folderId ?? null });

export const cloudUploadSource = (path: string, folderId: string | null) =>
  invoke<void>("cloud_upload_source", { path, folderId });

export const cloudRenameFile = (fileId: string, name: string) =>
  invoke<CloudFile>("cloud_rename_file", { fileId, name });

export const cloudMoveFile = (fileId: string, folderId: string | null) =>
  invoke<CloudFile>("cloud_move_file", { fileId, folderId });
