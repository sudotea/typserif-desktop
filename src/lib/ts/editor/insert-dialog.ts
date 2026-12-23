import { writable } from "svelte/store";

export type InsertDialog = "image" | "table" | "table-editor" | "data-table" | "document" | "symbol" | "emoji" | "figure-grid" | "notation";

export const insertDialogStore = writable<InsertDialog | null>(null);

export const insertOptions: { dialog: InsertDialog; label: string; icon: string }[] = [
  { dialog: "image", label: "Image", icon: "ph:image" },
  { dialog: "figure-grid", label: "Figure grid", icon: "ph:squares-four" },
  { dialog: "notation", label: "Notation table", icon: "mdi:sigma" },
  { dialog: "table", label: "Table", icon: "ph:table" },
  { dialog: "table-editor", label: "Edit table", icon: "mdi:table-edit" },
  { dialog: "data-table", label: "Table from file", icon: "ph:file-csv" },
  { dialog: "document", label: "Document", icon: "ph:file-text" },
  { dialog: "symbol", label: "Symbol", icon: "mdi:omega" },
  { dialog: "emoji", label: "Emoji", icon: "ph:smiley" }
];
