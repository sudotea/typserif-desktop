import type { Palette, ThemeDraft } from "./custom-themes";

type BuiltinPalettes = Record<"light" | "dark", Palette>;

const builtinPalettes: Record<string, BuiltinPalettes> = {
  cerberus: {
    light: {
      surface: "#ffffff", surface_muted: "#f8f8fa", surface_sunken: "#ececf0", line: "#e2e2e8", ink: "#18181b",
      ink_muted: "#5f5f6b", accent: "#4f46e5", accent_soft: "#eceafd", danger: "#dc2626", success: "#15803d",
      editor_background: "#ffffff", editor_text: "#18181b", selection: "#c7d2fe", active_line: "#f5f5f8", cursor: "#4f46e5",
      keyword: "#9333ea", string: "#0f766e", number: "#c2410c", comment: "#71717a", variable: "#18181b", function: "#4f46e5",
    },
    dark: {
      surface: "#121212", surface_muted: "#171717", surface_sunken: "#1f1f1f", line: "#262626", ink: "#f5f5f5",
      ink_muted: "#737373", accent: "#818cf8", accent_soft: "#262244", danger: "#f4736a", success: "#4cc47f",
      editor_background: "#171717", editor_text: "#f5f5f5", selection: "#262626", active_line: "#262626", cursor: "#f5f5f5",
      keyword: "#e879f9", string: "#2dd4bf", number: "#fbbf24", comment: "#737373", variable: "#f5f5f5", function: "#818cf8",
    },
  },
  catppuccin: {
    light: {
      surface: "#eff1f5", surface_muted: "#e6e9ef", surface_sunken: "#dce0e8", line: "#ccd0da", ink: "#4c4f69",
      ink_muted: "#6c6f85", accent: "#1e66f5", accent_soft: "#d6e2fd", danger: "#d20f39", success: "#40a02b",
      editor_background: "#eff1f5", editor_text: "#4c4f69", selection: "#ccd0da", active_line: "#e6e9ef", cursor: "#dc8a78",
      keyword: "#8839ef", string: "#40a02b", number: "#fe640b", comment: "#8c8fa1", variable: "#4c4f69", function: "#1e66f5",
    },
    dark: {
      surface: "#181825", surface_muted: "#1e1e2e", surface_sunken: "#45475a", line: "#313244", ink: "#cdd6f4",
      ink_muted: "#6c7086", accent: "#89b4fa", accent_soft: "#1e2f4d", danger: "#f4736a", success: "#4cc47f",
      editor_background: "#1e1e2e", editor_text: "#cdd6f4", selection: "#313244", active_line: "#313244", cursor: "#f5e0dc",
      keyword: "#cba6f7", string: "#a6e3a1", number: "#fab387", comment: "#6c7086", variable: "#cdd6f4", function: "#89b4fa",
    },
  },
  archlinux: {
    light: {
      surface: "#ffffff", surface_muted: "#f5f7f9", surface_sunken: "#e8edf1", line: "#d5dde3", ink: "#1f2328",
      ink_muted: "#59636e", accent: "#0a6ea8", accent_soft: "#e1f1fa", danger: "#cf222e", success: "#1a7f37",
      editor_background: "#ffffff", editor_text: "#1f2328", selection: "#b6e3ff", active_line: "#f5f7f9", cursor: "#0a6ea8",
      keyword: "#cf222e", string: "#0a3069", number: "#0550ae", comment: "#6e7781", variable: "#1f2328", function: "#8250df",
    },
    dark: {
      surface: "#010409", surface_muted: "#0d1117", surface_sunken: "#161b22", line: "#21262d", ink: "#c9d1d9",
      ink_muted: "#6e7681", accent: "#1793d1", accent_soft: "#0d2b3d", danger: "#f4736a", success: "#4cc47f",
      editor_background: "#0d1117", editor_text: "#c9d1d9", selection: "#21262d", active_line: "#21262d", cursor: "#c9d1d9",
      keyword: "#bc8cff", string: "#3fb950", number: "#ffa657", comment: "#6e7681", variable: "#c9d1d9", function: "#1793d1",
    },
  },
  sandstone: {
    light: {
      surface: "#fbf8f3", surface_muted: "#f4efe6", surface_sunken: "#eae3d6", line: "#dfd0b8", ink: "#222831",
      ink_muted: "#5c5f66", accent: "#7a6a52", accent_soft: "#efe7d9", danger: "#c0392b", success: "#2f7d4a",
      editor_background: "#fbf8f3", editor_text: "#222831", selection: "#e8dcc6", active_line: "#f4efe6", cursor: "#7a6a52",
      keyword: "#9a4f1e", string: "#4f6b2b", number: "#a0522d", comment: "#948979", variable: "#222831", function: "#5a4a35",
    },
    dark: {
      surface: "#1b2027", surface_muted: "#222831", surface_sunken: "#2c323b", line: "#393e46", ink: "#dfd0b8",
      ink_muted: "#948979", accent: "#b09f84", accent_soft: "#3a3730", danger: "#f4736a", success: "#4cc47f",
      editor_background: "#222831", editor_text: "#dfd0b8", selection: "#393e46", active_line: "#2a2f37", cursor: "#dfd0b8",
      keyword: "#d4a373", string: "#a3be8c", number: "#e0b872", comment: "#7d766a", variable: "#dfd0b8", function: "#c9b48f",
    },
  },
};

const DEFAULT_THEME = "cerberus";

export function builtinPalettesOf(id: string): BuiltinPalettes {
  const palettes = builtinPalettes[id] ?? builtinPalettes[DEFAULT_THEME];
  return { light: { ...palettes.light }, dark: { ...palettes.dark } };
}

export function builtinThemeDraft(id: string): ThemeDraft {
  return { name: "", ...builtinPalettesOf(id) };
}
