import { activeAccountKey } from "./active-account";
import { fetchCustomThemes, isCustomTheme, storeCustomThemes } from "./custom-themes";
import { app, applyAccent, applyColorTheme, updateCustomThemes } from "./state.svelte";
import { readStoredPreference, writeStoredPreference } from "./view-filters";

interface AccountLook {
  colorTheme: string;
  accent: string | null;
}

const STORAGE_KEY = "account-looks";

let shownAccountKey = "";

const savedLooks = () => readStoredPreference<Record<string, AccountLook>>(STORAGE_KEY, {});

export function rememberAccountLook() {
  const accountKey = activeAccountKey();
  if (!accountKey || accountKey !== shownAccountKey) return;
  writeStoredPreference(STORAGE_KEY, { ...savedLooks(), [accountKey]: { colorTheme: app.colorTheme, accent: app.accent } });
}

export function leaveAccountLook() {
  shownAccountKey = "";
}

export async function showAccountLook() {
  const accountKey = activeAccountKey();
  const themes = await fetchCustomThemes().catch(() => null);
  if (activeAccountKey() !== accountKey) return;

  const look = savedLooks()[accountKey];
  if (look && shownAccountKey !== accountKey) {
    if (themes) {
      storeCustomThemes(themes);
      app.customThemes = themes;
    }
    const isAvailable = !isCustomTheme(look.colorTheme) || app.customThemes.some((theme) => theme.key === look.colorTheme);
    if (!isAvailable && !themes) return;
    if (isAvailable) {
      applyColorTheme(look.colorTheme);
      applyAccent(look.accent);
    }
  }

  shownAccountKey = accountKey;
  if (themes) updateCustomThemes(themes);
  rememberAccountLook();
}
