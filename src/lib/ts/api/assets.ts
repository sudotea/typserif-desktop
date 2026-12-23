import { invoke } from "@tauri-apps/api/core";

export interface Asset {
  name: string;
  kind: "font" | "image" | "file";
  size: number;
  font_families: string[];
}

export const listAssets = () => invoke<Asset[]>("list_assets");

export interface Resource {
  name: string;
  reference: string;
  path: string;
  scope: "shared" | "project";
  kind: "font" | "image" | "file";
  size: number;
  font_families: string[];
}

export const listResources = (path: string) =>
  invoke<Resource[]>("list_resources", { path });

export interface Thumbnail {
  kind: "svg" | "image" | "markdown";
  data: string;
}

export const thumbnail = (path: string) =>
  invoke<Thumbnail>("thumbnail", { path });

export const clearThumbnails = () => invoke<void>("clear_thumbnails");

export interface ImageData {
  name: string;
  data: string;
  size: number;
  width: number | null;
  height: number | null;
}

export const listWorkspaceImages = () => invoke<{ name: string; path: string }[]>("list_workspace_images");

export const copyImageToFolder = (path: string, folder: string) =>
  invoke<string>("copy_image_to_folder", { path, folder });

export const readImage = (path: string) =>
  invoke<ImageData>("read_image", { path });

export const IMAGE_EXTENSIONS = ["png", "jpg", "jpeg", "gif", "svg", "webp"];

export function isImagePath(path: string): boolean {
  const extension = path.split(".").pop()?.toLowerCase() ?? "";
  return IMAGE_EXTENSIONS.includes(extension);
}

export function isPdfPath(path: string): boolean {
  return /\.(pdf|tys)$/i.test(path);
}

export const readFileBytes = async (path: string) =>
  new Uint8Array(await invoke<ArrayBuffer>("read_file_bytes", { path }));

export const readPdf = (path: string) =>
  invoke<ArrayBuffer>("read_pdf", { path });

export const pdfVersion = (path: string) => invoke<string>("pdf_version", { path });

export const replacePdf = (path: string, data: string, version: string) =>
  invoke<string | null>("replace_pdf", { path, data, version });

export const listFontFamilies = (path?: string) =>
  invoke<string[]>("list_font_families", { path: path ?? null });

export const importAssets = (sources: string[]) =>
  invoke<string[]>("import_assets", { sources });

export const deleteAsset = (name: string) =>
  invoke<void>("delete_asset", { name });
