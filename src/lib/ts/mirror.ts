import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { app } from "./state.svelte";

export interface MissingItem {
  space: string;
  kind: "folder" | "document" | "project" | "drawing";
  cloud_id: string;
  path: string;
  items: number;
  candidates: string[];
}

export interface MissingAnswer {
  space: string;
  kind: MissingItem["kind"];
  cloud_id: string;
  action: "renamed" | "trash" | "restore";
  new_path: string | null;
}

export interface MirrorReport {
  downloaded: number;
  uploaded: number;
  renamed: number;
  trashed_here: number;
  trashed_in_cloud: number;
  folders_created: number;
  waiting: number;
  missing: MissingItem[];
  problems: string[];
}

export interface ExtraSyncFolder {
  path: string;
  name: string;
  location: string;
  available: boolean;
}

export interface MirrorStatus {
  folder: string | null;
  extra_folders: ExtraSyncFolder[];
  running: boolean;
  last_run_at: string | null;
  last_report: MirrorReport | null;
}

export const DEFAULT_MIRROR_FOLDER = "Typserif";

export const mirrorStatus = () => invoke<MirrorStatus>("mirror_status");
export const setMirrorFolder = (folder: string | null) => invoke<void>("set_mirror_folder", { folder });
export const addExtraSyncFolders = (folders: string[]) => invoke<void>("add_extra_sync_folders", { folders });
export const removeExtraSyncFolder = (path: string) => invoke<void>("remove_extra_sync_folder", { path });
export const runMirrorNow = () => invoke<MirrorReport | null>("run_mirror_now");
export const answerMissingItems = (answers: MissingAnswer[]) => invoke<void>("answer_missing_items", { answers });
export const onMirrorFinished = (handler: (report: MirrorReport) => void) =>
  listen<MirrorReport>("mirror://finished", (event) => handler(event.payload));

export function describeReport(report: MirrorReport) {
  const parts = [`${report.downloaded} downloaded`, `${report.uploaded} uploaded`];
  if (report.renamed > 0) parts.push(`${report.renamed} renamed or moved`);
  if (report.trashed_here > 0) parts.push(`${report.trashed_here} moved to the local trash`);
  if (report.trashed_in_cloud > 0) parts.push(`${report.trashed_in_cloud} moved to the cloud trash`);
  if (report.folders_created > 0) parts.push(`${report.folders_created} cloud folders made`);
  if (report.waiting > 0) parts.push(`${report.waiting} new waiting for your answer`);
  return parts.join(", ");
}

export type MirrorRole = "root" | "extra" | "teams" | "shared";

const TEAMS_FOLDER = "Teams";
const SHARED_FOLDER = "Shared with me";

export function rememberSyncFolders(status: MirrorStatus | null) {
  app.mirrorFolder = status?.folder ?? null;
  app.extraSyncFolders = status?.folder ? status.extra_folders.map((folder) => folder.path) : [];
}

export async function refreshMirrorFolder() {
  rememberSyncFolders(await mirrorStatus().catch(() => null));
}

export function mirrorRole(path: string): MirrorRole | null {
  const root = app.mirrorFolder;
  if (!root) return null;
  if (path === root) return "root";
  if (app.extraSyncFolders.includes(path)) return "extra";
  if (path === `${root}/${TEAMS_FOLDER}`) return "teams";
  if (path === `${root}/${SHARED_FOLDER}`) return "shared";
  return null;
}

export const mirrorLabels: Record<MirrorRole, string> = {
  root: "Kept in sync with Typserif",
  extra: "Kept in sync with Typserif",
  teams: "Your team spaces, kept in sync with Typserif",
  shared: "Items shared with you, kept in sync with Typserif",
};
