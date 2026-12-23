import { invoke } from "@tauri-apps/api/core";

export interface Diagnostic {
  message: string;
  severity: string;
  file: string | null;
  line: number | null;
  column: number | null;
  offset: number | null;
  excerpt: { before: string; marked: string; after: string } | null;
  hints: string[];
}

export interface DocumentStats {
  pages: number;
  words: number;
  characters: number;
}

export interface SpeakerNote {
  text: string;
  svg?: string;
}

export interface CompileResult {
  pages: string[];
  stats: DocumentStats;
  diagnostics: Diagnostic[];
  notes?: (SpeakerNote | null)[];
}

export interface PagePoint {
  page: number;
  x: number;
  y: number;
}

export interface Caret extends PagePoint {
  height: number;
}

export interface SelectionBox extends PagePoint {
  width: number;
  height: number;
}

export interface MarkRequest {
  id: string;
  from: number;
  to: number;
  caret?: number;
}

export interface MarkPosition {
  id: string;
  caret: Caret | null;
  boxes: SelectionBox[];
}

export type ClickSearch = "nearest" | "above" | "below";

export type ClickTarget = { kind: "source"; path: string; offset: number; editable: boolean } | ({ kind: "page" } & PagePoint);

export interface PageRequest {
  entrypoint?: string;
  overrides?: Record<string, string>;
  removed?: string[];
}

export const renderTargetPages = (path: string, { entrypoint, overrides = {}, removed = [] }: PageRequest) =>
  invoke<string[]>("render_target_pages", { path, entrypoint: entrypoint ?? null, overrides, removed });

export interface BatchRowExport {
  entrypoint: string | null;
  values: Record<string, string>;
  folder: string;
  fileName: string;
}

export const exportBatchRow = (path: string, row: BatchRowExport) => invoke<void>("export_batch_row", { path, ...row });

export const liveCursor = (seq: number, file: string, offset: number) =>
  invoke<PagePoint[]>("live_cursor", { seq, file, offset });

export const liveCaret = (seq: number, file: string, offset: number) =>
  invoke<Caret | null>("live_caret", { seq, file, offset });

export const liveClick = (seq: number, point: PagePoint, search?: ClickSearch) =>
  invoke<ClickTarget | null>("live_click", { seq, page: point.page, x: point.x, y: point.y, search: search ?? null });

export const liveMarks = (seq: number, file: string, marks: MarkRequest[]) =>
  invoke<MarkPosition[]>("live_marks", { seq, file, marks });

export const savePdf = (destination: string, data: string) => invoke<void>("save_pdf", { destination, data });

export const exportTarget = (
  path: string,
  format: string,
  destination: string,
  sourceFile?: string | null,
) => invoke<string>("export_target", { path, format, destination, sourceFile: sourceFile ?? null });

export const pandocVersion = () => invoke<string | null>("pandoc_version");

export const pandocImport = (parent: string, source: string) =>
  invoke<string>("pandoc_import", { parent, source });

export const renderTargetPng = (path: string) =>
  invoke<number[]>("render_target_png", { path });
