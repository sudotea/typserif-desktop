import * as api from "./api";
import type { BrowseEntry } from "./api";
import { isDataName } from "./data-table/data-file";
import { isMarkdownPath } from "./editor/file-kind";
import { formatSize } from "./file-size";

const kindIcons = {
  project: "mdi:folder-star",
  folder: "mdi:folder",
  document: "mdi:file-document",
  drawing: "mdi:draw",
  file: "mdi:file",
};

export function entryIcon(entry: BrowseEntry): string {
  if (entry.kind === "file" && api.isPdfPath(entry.path)) return "mdi:file-pdf-box";
  if (entry.kind === "file" && api.isImagePath(entry.path)) return "mdi:image";
  if (entry.kind === "file" && isDataName(entry.path)) return "mdi:table";
  if (entry.kind === "file" && isMarkdownPath(entry.path)) return "mdi:language-markdown";
  return kindIcons[entry.kind];
}

export function entryTypeLabel(entry: BrowseEntry): string {
  if (entry.kind === "project") return "Project";
  if (entry.kind === "folder") return "Folder";
  if (entry.kind === "document") return "Document";
  if (entry.kind === "drawing") return "Drawing";
  if (api.isPdfPath(entry.path)) return "PDF";
  if (api.isImagePath(entry.path)) return "Image";
  if (isMarkdownPath(entry.path)) return "Markdown";
  return "File";
}

export function isContainer(entry: BrowseEntry): boolean {
  return entry.kind === "folder" || entry.kind === "project";
}

export function relativeTime(value: string | null): string {
  if (!value) return "";
  const then = new Date(value).getTime();
  if (Number.isNaN(then)) return "";

  const minutes = Math.round((Date.now() - then) / 60000);
  if (minutes < 1) return "just now";
  if (minutes < 60) return `${minutes}m ago`;
  if (minutes < 1440) return `${Math.round(minutes / 60)}h ago`;
  return `${Math.round(minutes / 1440)}d ago`;
}

export function syncLabel(entry: BrowseEntry): string {
  if (entry.sync_state === "pending") return "Local changes not yet synced";
  if (entry.sync_state === "synced") {
    const when = relativeTime(entry.last_synced_at);
    return when ? `Synced ${when}` : "Synced";
  }
  return "Linked to the cloud";
}

export function formatDate(value: string | null): string {
  if (!value) return "";
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? "" : date.toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });
}

export function sizeLabel(entry: BrowseEntry): string {
  return isContainer(entry) ? `${entry.child_count} items` : formatSize(entry.size);
}
