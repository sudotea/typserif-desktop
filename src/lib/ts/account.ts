import { leaveAccountLook } from "#lib/ts/account-look";
import * as api from "#lib/ts/api";
import { clearCloudSpaces } from "#lib/ts/cloud-spaces";
import { forgetSnippets } from "#lib/ts/editor/snippets";
import { closeDrawing } from "#lib/ts/drawing/open.svelte";
import { closeFilePage } from "#lib/ts/file-page.svelte";
import { forgetNotifications, refreshUnread } from "#lib/ts/notifications";
import { closePdfPage } from "#lib/ts/pdf-page.svelte";
import { deviceThemes } from "#lib/ts/custom-themes";
import { app, closeTarget, refreshAccount, refreshCloud, refreshEntries, restartAutoSync, setError, setStatus, updateCustomThemes } from "#lib/ts/state.svelte";
import { forgetTags } from "#lib/ts/tags";

function forgetAccountData() {
  app.cloudSpace = null;
  app.cloudFolder = null;
  forgetSnippets();
  forgetTags();
  forgetNotifications();
}

export async function showActiveAccount() {
  forgetAccountData();
  app.settings = await api.getSettings();
  restartAutoSync();
  await refreshAccount();
  void refreshUnread();
}

export async function signOut() {
  try {
    await api.cloudLogout();
    app.account = null;
    app.cloudProjects = [];
    forgetAccountData();
    leaveAccountLook();
    await clearCloudSpaces();
    updateCustomThemes(deviceThemes());
    app.scope = "local";
    app.settings = await api.getSettings();
  } catch (error) {
    setError(error);
  }
}

export async function switchAccount(account: api.SavedAccount) {
  try {
    if (app.view === "editor") await closeTarget();
    if (app.view === "drawing") await closeDrawing();
    if (app.view === "file") closeFilePage();
    if (app.view === "pdf" && !(await closePdfPage())) return;
    await api.cloudSwitchAccount(account.key);
    await showActiveAccount();
    await refreshEntries();
    if (app.scope === "cloud") await refreshCloud();
    setStatus(`Switched to ${account.username || account.email}`);
  } catch (error) {
    setError(error);
  }
}

export async function forgetAccount(account: api.SavedAccount) {
  try {
    await api.cloudForgetAccount(account.key);
  } catch (error) {
    setError(error);
  }
}

const savedAvatars = new Map<string, Promise<string | null>>();

export function savedAccountAvatar(accountKey: string): Promise<string | null> {
  let pending = savedAvatars.get(accountKey);
  if (!pending) {
    pending = api.cloudSavedAccountAvatar(accountKey).catch(() => {
      savedAvatars.delete(accountKey);
      return null;
    });
    savedAvatars.set(accountKey, pending);
  }
  return pending;
}

export function serverName(serverUrl: string) {
  return serverUrl.replace(/^https?:\/\//, "").replace(/\/+$/, "");
}
