import { builtinPalettesOf } from "./builtin-palettes";
import { normalizeColor, paletteKeys, type Mode, type Palette, type ThemeDraft } from "./custom-themes";

const DEFAULT_THEME = "cerberus";
export const MAX_THEME_NAME_LENGTH = 40;
const MODES: Mode[] = ["light", "dark"];

type Fields = Record<string, string>;

function readDoubleQuoted(value: string, lineNumber: number): string {
  const quoted = /^"(?:[^"\\]|\\.)*"/.exec(value);
  if (!quoted) throw new Error(`Line ${lineNumber} is missing a closing quote.`);
  try {
    return JSON.parse(quoted[0]);
  } catch {
    throw new Error(`Line ${lineNumber} has an unreadable value.`);
  }
}

function readValue(text: string, lineNumber: number) {
  const value = text.trim();
  const quote = value[0];
  if (quote === '"') return readDoubleQuoted(value, lineNumber);
  if (quote !== "'") return value.replace(/(^|\s)#.*$/, "").trim();
  const quoted = /^'((?:[^']|'')*)'/.exec(value);
  if (!quoted) throw new Error(`Line ${lineNumber} is missing a closing quote.`);
  return quoted[1].replaceAll("''", "'");
}

function isMode(key: string): key is Mode {
  return MODES.some((mode) => mode === key);
}

function readLines(text: string) {
  let name = "";
  let section: string | null = null;
  const palettes: Partial<Record<Mode, Fields>> = {};

  text.replace(/^\uFEFF/, "").split(/\r?\n/).forEach((line, index) => {
    const content = line.trim();
    if (!content || content.startsWith("#") || content === "---" || content === "...") return;

    const match = /^(\s*)["']?([\w-]+)["']?\s*:(?:\s+(.*))?$/.exec(line);
    if (!match) throw new Error(`Line ${index + 1} is not valid. Write it as "name: value".`);
    const [, indent, key, rest = ""] = match;
    const value = readValue(rest, index + 1);

    if (indent) {
      if (section && isMode(section)) palettes[section] = { ...palettes[section], [key]: value };
      return;
    }
    section = key;
    if (key === "name") name = value;
    if (isMode(key)) palettes[key] = {};
  });
  return { name, palettes };
}

function readPalette(fields: Fields | undefined, mode: Mode): Palette {
  const palette = builtinPalettesOf(DEFAULT_THEME)[mode];
  for (const key of paletteKeys) {
    if (fields?.[key] === undefined) continue;
    const color = normalizeColor(fields[key]);
    if (!color) throw new Error(`${mode}.${key} must be a color in quotes, like "#1e66f5".`);
    palette[key] = color;
  }
  return palette;
}

export function parseThemeYaml(text: string, fileName: string): ThemeDraft {
  const { name, palettes } = readLines(text);
  if (!palettes.light && !palettes.dark) throw new Error("The file needs light or dark colors.");
  return {
    name: (name || fileName.replace(/\.ya?ml$/i, "")).slice(0, MAX_THEME_NAME_LENGTH),
    light: readPalette(palettes.light, "light"),
    dark: readPalette(palettes.dark, "dark"),
  };
}

function paletteLines(mode: Mode, palette: Palette) {
  return [`${mode}:`, ...paletteKeys.map((key) => `  ${key}: "${palette[key]}"`)];
}

export function themeToYaml(draft: ThemeDraft) {
  return [`name: ${JSON.stringify(draft.name)}`, ...MODES.flatMap((mode) => paletteLines(mode, draft[mode])), ""].join("\n");
}
