import { open } from "@tauri-apps/plugin-dialog";
import { DATA_FILE_ENDINGS } from "#lib/ts/data-table/data-file";
import { pandocImportExtensions } from "#lib/ts/export-formats";

export const IMAGE_EXTENSIONS = ["png", "jpg", "jpeg", "gif", "svg", "webp"];
export const FONT_EXTENSIONS = ["ttf", "otf", "ttc", "otc"];

export type PickKind = "all" | "assets" | "images" | "fonts" | "convertible" | "archives" | "drawings" | "documents" | "data";

const SINGLE_FILE_KINDS: PickKind[] = ["archives", "drawings", "documents", "data"];

const FILTERS: Record<Exclude<PickKind, "all">, { name: string; extensions: string[] }[]> = {
  assets: [
    { name: "Images and fonts", extensions: [...IMAGE_EXTENSIONS, ...FONT_EXTENSIONS] },
    { name: "Images", extensions: IMAGE_EXTENSIONS },
    { name: "Fonts", extensions: FONT_EXTENSIONS },
  ],
  images: [{ name: "Images", extensions: IMAGE_EXTENSIONS }],
  fonts: [{ name: "Fonts", extensions: FONT_EXTENSIONS }],
  convertible: [{ name: "Word, LaTeX, Markdown or HTML", extensions: pandocImportExtensions }],
  archives: [{ name: "ZIP archive", extensions: ["zip"] }],
  drawings: [{ name: "Excalidraw drawing", extensions: ["excalidraw", "json"] }],
  documents: [{ name: "Word file or Notion export", extensions: ["docx", "zip"] }],
  data: [{ name: "CSV or Excel file", extensions: DATA_FILE_ENDINGS }],
};

export async function pickFiles(kind: PickKind = "all"): Promise<string[]> {
  const selected = await open({
    multiple: !SINGLE_FILE_KINDS.includes(kind),
    filters: kind === "all" ? undefined : FILTERS[kind],
  });

  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}
