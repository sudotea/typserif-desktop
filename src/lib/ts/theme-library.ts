import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import * as api from "./api";
import { builtinThemeDraft } from "./builtin-palettes";
import { cloneDraft, DEVICE_PREFIX, fetchCustomThemes, personalThemesAllowed, removeDeviceTheme, saveDeviceTheme, type CustomTheme, type ThemeDraft } from "./custom-themes";
import { app, applyColorTheme, confirmServerHas, updateCustomThemes } from "./state.svelte";
import { themeToYaml } from "./theme-yaml";

const PERSONAL_PREFIX = "personal:";

const isPersonal = (key: string) => key.startsWith(PERSONAL_PREFIX);
const personalId = (key: string) => key.slice(PERSONAL_PREFIX.length);

export function currentThemeDraft(): ThemeDraft {
  const custom = app.customThemes.find((theme) => theme.key === app.colorTheme);
  return { ...(custom ? cloneDraft(custom) : builtinThemeDraft(app.colorTheme)), name: "" };
}

export function canChangeTheme(theme: CustomTheme) {
  return isPersonal(theme.key) || theme.key.startsWith(DEVICE_PREFIX);
}

function showTheme(theme: CustomTheme) {
  updateCustomThemes([...app.customThemes.filter((existing) => existing.key !== theme.key), theme]);
}

async function requireThemeSupport() {
  if (!(await confirmServerHas("theme-upload"))) throw new Error("Connect to an up to date Typserif server to change this theme.");
}

async function savesToAccount() {
  if (!app.account || !(await confirmServerHas("theme-upload"))) return false;
  await fetchCustomThemes();
  return personalThemesAllowed();
}

async function createTheme(draft: ThemeDraft): Promise<CustomTheme> {
  if (!(await savesToAccount())) return saveDeviceTheme(draft);
  const { id } = await api.cloudCreateTheme(draft);
  return { ...draft, key: `${PERSONAL_PREFIX}${id}` };
}

export async function saveTheme(draft: ThemeDraft, key?: string) {
  if (!key) {
    const theme = await createTheme(draft);
    showTheme(theme);
    applyColorTheme(theme.key);
    return;
  }
  if (isPersonal(key)) {
    await requireThemeSupport();
    await api.cloudUpdateTheme(personalId(key), draft);
    showTheme({ ...draft, key });
    return;
  }
  showTheme(saveDeviceTheme(draft, key));
}

export async function removeTheme(theme: CustomTheme) {
  if (isPersonal(theme.key)) {
    await requireThemeSupport();
    await api.cloudDeleteTheme(personalId(theme.key));
  } else {
    removeDeviceTheme(theme.key);
  }
  updateCustomThemes(app.customThemes.filter((existing) => existing.key !== theme.key));
}

export async function downloadTheme(draft: ThemeDraft) {
  const fileName = (draft.name || "theme").replace(/[^\w.-]+/g, "-").toLowerCase();
  const destination = await save({ defaultPath: `${fileName}.yml`, filters: [{ name: "YAML theme", extensions: ["yml", "yaml"] }] });
  if (destination) await invoke<void>("save_theme_file", { destination, text: themeToYaml(draft) });
}
