import { invoke } from "@tauri-apps/api/core";
import type { ThemeDraft } from "../custom-themes";

export interface CloudStars {
  documents: { id: string; title: string }[];
  projects: { id: string; name: string }[];
}

export interface TrashEntry {
  id: string;
  kind: string;
  item_id: string | null;
  name: string;
  original_folder_name: string | null;
  deleted_at: string;
  deleted_by_name: string | null;
  expires_at: string | null;
}

export interface TrashListing {
  retention_days: number;
  items: TrashEntry[];
}

export interface CloudTextMatch {
  id: string;
  title: string;
  shared: boolean;
  match_count: number;
  snippet: string;
}

export const cloudSearchText = (query: string, sharedOnly: boolean) =>
  invoke<CloudTextMatch[]>("cloud_search_text", { query, sharedOnly });

export const cloudCreateTheme = (theme: ThemeDraft) => invoke<{ id: string }>("cloud_create_theme", { theme });

export const cloudUpdateTheme = (id: string, theme: ThemeDraft) => invoke<void>("cloud_update_theme", { id, theme });

export const cloudDeleteTheme = (id: string) => invoke<void>("cloud_delete_theme", { id });

export const cloudStars = () => invoke<CloudStars>("cloud_stars");

export const cloudSetStar = (kind: string, id: string, starred: boolean) =>
  invoke<void>("cloud_set_star", { kind, id, starred });

export const cloudTrash = () => invoke<TrashListing>("cloud_trash");

export const cloudRestoreTrashEntry = (id: string) => invoke<void>("cloud_restore_trash_entry", { id });

export const cloudDeleteTrashEntry = (id: string) => invoke<void>("cloud_delete_trash_entry", { id });

export const cloudEmptyTrash = () => invoke<{ deleted: number }>("cloud_empty_trash");
