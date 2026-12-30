import { invoke } from "@tauri-apps/api/core";
import { readableTextOn } from "./colors";
import type { ThemeColors } from "./editor-theme";

export type Mode = "light" | "dark";

export const appColorFields = [
  { key: "surface", label: "Surface" },
  { key: "surface_muted", label: "Background" },
  { key: "surface_sunken", label: "Sunken" },
  { key: "line", label: "Borders" },
  { key: "ink", label: "Text" },
  { key: "ink_muted", label: "Muted text" },
  { key: "accent", label: "Accent" },
  { key: "accent_soft", label: "Soft accent" },
  { key: "danger", label: "Danger" },
  { key: "success", label: "Success" },
] as const;

export const editorColorFields = [
  { key: "editor_background", label: "Background" },
  { key: "editor_text", label: "Text" },
  { key: "selection", label: "Selection" },
  { key: "active_line", label: "Active line" },
  { key: "cursor", label: "Cursor" },
  { key: "keyword", label: "Keywords" },
  { key: "string", label: "Strings" },
  { key: "number", label: "Numbers" },
  { key: "comment", label: "Comments" },
  { key: "variable", label: "Variables" },
  { key: "function", label: "Functions" },
] as const;

export type PaletteKey = (typeof appColorFields)[number]["key"] | (typeof editorColorFields)[number]["key"];
export const paletteKeys: PaletteKey[] = [...appColorFields, ...editorColorFields].map((field) => field.key);

export type Palette = Record<PaletteKey, string>;

export interface ThemeDraft {
  name: string;
  light: Palette;
  dark: Palette;
}

export interface CustomTheme extends ThemeDraft {
  key: string;
}

interface ServerTheme {
  id: string;
  name: string;
  light: Record<string, unknown>;
  dark: Record<string, unknown>;
}

interface ThemeLibrary {
  site: ServerTheme[];
  personal: ServerTheme[];
  personal_enabled: boolean;
}

export const CUSTOM_THEME_NAME = "custom";
const STORAGE_KEY = "typst-desktop-custom-themes";
const STYLE_ID = "custom-theme-colors";
const HEX_COLOR = /^#[0-9a-f]{6}$/i;

const SERVER_PREFIXES = ["site:", "personal:"];
export const DEVICE_PREFIX = "device:";

let currentThemes: CustomTheme[] = [];
let personalEnabled = false;

export function normalizeColor(value: string) {
  const color = value.trim().toLowerCase();
  if (HEX_COLOR.test(color)) return color;
  if (/^#[0-9a-f]{3}$/.test(color)) return `#${[...color.slice(1)].map((digit) => digit + digit).join("")}`;
  return null;
}

export function cloneDraft({ name, light, dark }: ThemeDraft): ThemeDraft {
  return { name, light: { ...light }, dark: { ...dark } };
}

function readPalette(saved: Record<string, unknown> | undefined): Palette | null {
  const colors: Record<string, unknown> = { selection: saved?.accent_soft, active_line: saved?.surface_muted, ...saved };
  const entries = paletteKeys.map((key) => [key, colors[key]] as const);
  if (!entries.every(([, color]) => typeof color === "string" && HEX_COLOR.test(color))) return null;
  return Object.fromEntries(entries) as Palette;
}

function readTheme(key: string, theme: Omit<ServerTheme, "id">): CustomTheme | null {
  const light = readPalette(theme.light);
  const dark = readPalette(theme.dark);
  return light && dark ? { key, name: String(theme.name), light, dark } : null;
}

export async function fetchCustomThemes(): Promise<CustomTheme[]> {
  const library = await invoke<ThemeLibrary>("cloud_themes");
  personalEnabled = library.personal_enabled;
  const personal = library.personal_enabled ? library.personal : [];
  return [
    ...library.site.map((theme) => readTheme(`site:${theme.id}`, theme)),
    ...personal.map((theme) => readTheme(`personal:${theme.id}`, theme)),
    ...deviceThemes(),
  ].filter((theme) => theme !== null);
}

export const personalThemesAllowed = () => personalEnabled;

export function deviceThemes(): CustomTheme[] {
  return currentThemes.filter((theme) => theme.key.startsWith(DEVICE_PREFIX));
}

export function saveDeviceTheme(draft: ThemeDraft, key = `${DEVICE_PREFIX}${crypto.randomUUID()}`): CustomTheme {
  const others = currentThemes.filter((theme) => theme.key !== key);
  const isTaken = others.some((theme) => theme.key.startsWith(DEVICE_PREFIX) && theme.name.toLowerCase() === draft.name.toLowerCase());
  if (isTaken) throw new Error("You already have a theme with this name.");
  const theme = { ...cloneDraft(draft), key };
  storeCustomThemes([...others, theme]);
  return theme;
}

export function removeDeviceTheme(key: string) {
  storeCustomThemes(currentThemes.filter((theme) => theme.key !== key));
}

export function storedCustomThemes(): CustomTheme[] {
  try {
    const saved: CustomTheme[] = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
    currentThemes = saved.map((theme) => readTheme(theme.key, theme)).filter((theme) => theme !== null);
  } catch {
    currentThemes = [];
  }
  return currentThemes;
}

export function storeCustomThemes(themes: CustomTheme[]) {
  currentThemes = themes;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(themes));
  } catch {}
}

export function isCustomTheme(key: string) {
  return [...SERVER_PREFIXES, DEVICE_PREFIX].some((prefix) => key.startsWith(prefix));
}

function findPalette(key: string, mode: Mode) {
  return currentThemes.find((theme) => theme.key === key)?.[mode] ?? null;
}

export function customEditorColors(key: string, mode: Mode): ThemeColors | null {
  const palette = findPalette(key, mode);
  if (!palette) return null;
  const { cursor, keyword, string, number, comment, variable } = palette;
  return { text: palette.editor_text, cursor, keyword, string, number, comment, variable, function: palette.function, heading: palette.accent };
}

function mix(color: string, percent: number, other: string) {
  return `color-mix(in srgb, ${color} ${percent}%, ${other})`;
}

function appColors(palette: Palette, mode: Mode): Record<string, string> {
  const isDark = mode === "dark";
  const raised = isDark ? mix(palette.surface_muted, 94, palette.ink) : mix(palette.surface, 50, "#ffffff");
  return {
    surface: palette.surface,
    "surface-muted": palette.surface_muted,
    "surface-sunken": palette.surface_sunken,
    "surface-raised": raised,
    control: isDark ? mix(palette.surface_muted, 88, "#000000") : raised,
    button: isDark ? mix(palette.surface_muted, 86, palette.ink) : raised,
    canvas: isDark ? mix(palette.surface, 85, "#000000") : palette.surface_sunken,
    editor: palette.editor_background,
    line: palette.line,
    "line-strong": mix(palette.line, 82, palette.ink),
    ink: palette.ink,
    "ink-muted": palette.ink_muted,
    "ink-subtle": mix(palette.ink_muted, 85, palette.surface),
    accent: palette.accent,
    "accent-soft": palette.accent_soft,
    "on-accent": readableTextOn(palette.accent),
    danger: palette.danger,
    "on-danger": readableTextOn(palette.danger),
    success: palette.success,
  };
}

export function showCustomColors(key: string, mode: Mode) {
  document.getElementById(STYLE_ID)?.remove();
  const palette = findPalette(key, mode);
  if (!palette) return;
  const declarations = Object.entries(appColors(palette, mode)).map(([name, color]) => `--color-${name}: ${color};`);
  const style = document.createElement("style");
  style.id = STYLE_ID;
  style.textContent = `:root[data-color-theme="${CUSTOM_THEME_NAME}"] { ${declarations.join(" ")} }`;
  document.head.append(style);
}
