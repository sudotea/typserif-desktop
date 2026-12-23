import { invoke } from "@tauri-apps/api/core";

export interface Settings {
  workspace_root: string;
  server_url: string;
  device_token: string | null;
  account_email: string | null;
  account_username: string | null;
  autosave_seconds: number;
  sync_seconds: number;
  background_sync: boolean;
}

export interface AppInfo {
  version: string;
  typst_version: string;
  authors: string;
  license: string;
  tauri_version: string;
}

export const appInfo = () => invoke<AppInfo>("app_info");

export const getSettings = () => invoke<Settings>("get_settings");

export const updateSettings = (changes: {
  workspaceRoot?: string;
  serverUrl?: string;
  autosaveSeconds?: number;
  syncSeconds?: number;
  backgroundSync?: boolean;
}) => invoke<Settings>("update_settings", changes);
