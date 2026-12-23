import { invoke } from "@tauri-apps/api/core";

export interface Account {
  user_id: string;
  username: string;
  email: string;
}

export interface CloudStorage {
  documents_size_bytes: number;
  files_size_bytes: number;
  projects_size_bytes: number;
  fonts_size_bytes: number;
  trash_size_bytes: number;
  total_size_bytes: number;
  quota_bytes: number;
}

export const cloudStorage = () => invoke<CloudStorage>("cloud_storage");

export interface CompatibilityStatus {
  compatible: boolean;
  server_version: string;
  desktop_version: string;
  min_server_version: string;
  min_desktop_version: string;
  message: string | null;
  features: string[];
}

export const cloudCheckCompatibility = (serverUrl: string) =>
  invoke<CompatibilityStatus>("cloud_check_compatibility", { serverUrl });

export const cloudSignInUrl = (serverUrl: string) =>
  invoke<string>("cloud_sign_in_url", { serverUrl });

export const cloudLogin = (serverUrl: string, code: string) =>
  invoke<Account>("cloud_login", { serverUrl, code });

export const cloudLogout = () => invoke<void>("cloud_logout");

export interface SavedAccount {
  key: string;
  server_url: string;
  email: string;
  username: string;
  active: boolean;
}

export const cloudSavedAccounts = () => invoke<SavedAccount[]>("cloud_saved_accounts");

export const cloudSwitchAccount = (key: string) => invoke<void>("cloud_switch_account", { key });

export const cloudForgetAccount = (key: string) => invoke<void>("cloud_forget_account", { key });

export const cloudSavedAccountAvatar = (key: string) => invoke<string | null>("cloud_saved_account_avatar", { key });

export const cloudAccount = () => invoke<Account | null>("cloud_account");

export const cloudWsStart = () => invoke<void>("cloud_ws_start");

export const cloudWsStop = () => invoke<void>("cloud_ws_stop");

export const cloudWsStatus = () => invoke<string>("cloud_ws_status");

export interface CloudSpace {
  id: string;
  name: string;
  role: string;
  member_count: number;
  description?: string | null;
  icon?: string | null;
  color?: string | null;
}

export const cloudListSpaces = () => invoke<CloudSpace[]>("cloud_list_spaces");

export const cloudSetSpace = (teamId: string | null) =>
  invoke<void>("cloud_set_space", { teamId });
