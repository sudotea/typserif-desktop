import { invoke } from "@tauri-apps/api/core";
import type { DocumentLanguage } from "../document-language";
import type { GitLinkRequest } from "../git";
import type { CloudFile } from "./cloud-files";
import type { ProjectSummary } from "./cloud-items";

export const cloudImportZip = (source: string, folderId: string | null) =>
  invoke<ProjectSummary>("cloud_import_zip", { source, folderId });

export const cloudImportDocument = (source: string, language: DocumentLanguage, folderId: string | null) =>
  invoke<ProjectSummary>("cloud_import_document", { source, language, folderId });

export const cloudConvertDocument = (source: string, folderId: string | null) =>
  invoke<void>("cloud_convert_document", { source, folderId });

export const cloudImportRepository = (name: string, request: GitLinkRequest, folderId: string | null) =>
  invoke<ProjectSummary>("cloud_import_repository", { name, request, folderId });

export const cloudCreateMarkdown = (name: string, folderId: string | null) =>
  invoke<CloudFile>("cloud_create_markdown", { name, folderId });
