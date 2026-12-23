import { rememberAccountLook } from "../account-look";
import { accentSoft, readableTextOn } from "../colors";
import {
  CUSTOM_THEME_NAME,
  isCustomTheme,
  showCustomColors,
  storeCustomThemes,
  storedCustomThemes,
  type CustomTheme,
} from "../custom-themes";
import { app, type ColorTheme, type ContrastLevel, type TextScale, type ThemePreference } from "./app.svelte";

const DEFAULT_COLOR_THEME = "catppuccin";

export const colorThemes: { id: ColorTheme; label: string; accent: string; icon: string }[] = [
  { id: "cerberus", label: "Cerberus", accent: "#4f46e5", icon: "mdi:dog" },
  { id: "catppuccin", label: "Catppuccin", accent: "#1e66f5", icon: "mdi:cat" },
  { id: "archlinux", label: "Arch Linux", accent: "#0a6ea8", icon: "mdi:penguin" },
  { id: "sandstone", label: "Sandstone", accent: "#7a6a52", icon: "mdi:terrain" },
];

const THEME_KEY = "typst-desktop-theme";
const COLOR_THEME_KEY = "typst-desktop-color-theme";
const ACCENT_KEY = "typst-desktop-accent";
const TEXT_SCALE_KEY = "typst-desktop-text-scale";
const REDUCE_MOTION_KEY = "typst-desktop-reduce-motion";
const CONTRAST_KEY = "typst-desktop-contrast";

const TEXT_SCALE_PX: Record<TextScale, number> = {
  small: 14,
  default: 16,
  large: 18,
  xlarge: 20,
};

let systemThemeQuery: MediaQueryList | null = null;

function resolveTheme(preference: ThemePreference): "light" | "dark" {
  if (preference !== "system") return preference;

  if (!systemThemeQuery) {
    systemThemeQuery = window.matchMedia("(prefers-color-scheme: dark)");
    systemThemeQuery.addEventListener("change", () => {
      if (app.themePreference === "system") applyTheme("system");
    });
  }

  return systemThemeQuery.matches ? "dark" : "light";
}

export function applyTheme(preference: ThemePreference) {
  app.themePreference = preference;
  app.theme = resolveTheme(preference);
  document.documentElement.dataset.theme = app.theme;
  showCustomColors(app.colorTheme, app.theme);
  localStorage.setItem(THEME_KEY, preference);

  if (app.accent) applyAccent(app.accent);
}

function showColorTheme(theme: ColorTheme) {
  app.colorTheme = theme;
  document.documentElement.dataset.colorTheme = isCustomTheme(theme) ? CUSTOM_THEME_NAME : theme;
  showCustomColors(theme, app.theme);
}

export function updateCustomThemes(themes: CustomTheme[]) {
  const removed = isCustomTheme(app.colorTheme) && !themes.some((theme) => theme.key === app.colorTheme);
  storeCustomThemes(themes);
  app.customThemes = themes;
  if (removed) applyColorTheme(DEFAULT_COLOR_THEME);
  else showColorTheme(app.colorTheme);
}

export function applyColorTheme(theme: ColorTheme) {
  showColorTheme(theme);
  localStorage.setItem(COLOR_THEME_KEY, theme);
  applyAccent(null);
}

export function applyAccent(color: string | null) {
  app.accent = color;
  const root = document.documentElement.style;

  if (color) {
    root.setProperty("--color-accent", color);
    root.setProperty("--color-accent-soft", accentSoft(color, app.theme === "dark"));
    root.setProperty("--color-on-accent", readableTextOn(color));
    localStorage.setItem(ACCENT_KEY, color);
  } else {
    root.removeProperty("--color-accent");
    root.removeProperty("--color-accent-soft");
    root.removeProperty("--color-on-accent");
    localStorage.removeItem(ACCENT_KEY);
  }
  rememberAccountLook();
}

export function applyTextScale(scale: TextScale) {
  app.textScale = scale;
  document.documentElement.style.fontSize = `${TEXT_SCALE_PX[scale]}px`;
  localStorage.setItem(TEXT_SCALE_KEY, scale);
}

export function applyReduceMotion(enabled: boolean) {
  app.reduceMotion = enabled;
  if (enabled) {
    document.documentElement.dataset.reduceMotion = "true";
  } else {
    delete document.documentElement.dataset.reduceMotion;
  }
  localStorage.setItem(REDUCE_MOTION_KEY, String(enabled));
}

export function applyContrast(level: ContrastLevel) {
  app.contrast = level;
  if (level === "high") {
    document.documentElement.dataset.contrast = "high";
  } else {
    delete document.documentElement.dataset.contrast;
  }
  localStorage.setItem(CONTRAST_KEY, level);
}

export function loadAppearance() {
  const storedTheme = localStorage.getItem(THEME_KEY);
  applyTheme(
    storedTheme === "dark" || storedTheme === "light" || storedTheme === "system"
      ? storedTheme
      : "light",
  );

  const storedColorTheme = localStorage.getItem(COLOR_THEME_KEY);
  app.customThemes = storedCustomThemes();
  const knownThemes = [...colorThemes.map((entry) => entry.id), ...app.customThemes.map((theme) => theme.key)];
  showColorTheme(storedColorTheme && knownThemes.includes(storedColorTheme) ? storedColorTheme : DEFAULT_COLOR_THEME);

  const storedAccent = localStorage.getItem(ACCENT_KEY);
  if (storedAccent) applyAccent(storedAccent);

  const storedTextScale = localStorage.getItem(TEXT_SCALE_KEY);
  applyTextScale(
    storedTextScale === "small" ||
      storedTextScale === "large" ||
      storedTextScale === "xlarge"
      ? storedTextScale
      : "default",
  );

  applyReduceMotion(localStorage.getItem(REDUCE_MOTION_KEY) === "true");
  applyContrast(localStorage.getItem(CONTRAST_KEY) === "high" ? "high" : "normal");
}
