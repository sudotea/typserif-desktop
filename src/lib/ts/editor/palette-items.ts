import type { BrowseEntry } from "#lib/ts/api";
import { fuzzyMatch } from "./slash/fuzzy-match";
import type { SlashCommand } from "./slash/slash-command-types";

export interface PaletteHeading {
  file: string;
  title: string;
  depth: number;
  offset: number;
}

export interface PaletteAction {
  id: string;
  label: string;
  description: string;
  icon: string;
  keywords: string[];
  run: () => void;
}

export type PaletteItem =
  | { kind: "file"; id: string }
  | { kind: "heading"; id: string; heading: PaletteHeading }
  | { kind: "entry"; id: string; entry: BrowseEntry }
  | { kind: "command"; id: string; command: SlashCommand }
  | { kind: "action"; id: string; action: PaletteAction };

export interface PaletteSource {
  files: string[];
  openTabs: string[];
  headings: PaletteHeading[];
  entries: BrowseEntry[];
  actions: PaletteAction[];
  commandsFor: (search: string) => SlashCommand[];
}

interface RankedItem {
  item: PaletteItem;
  score: number;
}

const MAX_RESULTS = 100;
const HEADING_PENALTY = 4;
const ENTRY_PENALTY = 8;

function fileItem(path: string): PaletteItem {
  return { kind: "file", id: path };
}

function headingItem(heading: PaletteHeading): PaletteItem {
  return { kind: "heading", id: `${heading.file}:${heading.offset}`, heading };
}

function entryItem(entry: BrowseEntry): PaletteItem {
  return { kind: "entry", id: entry.path, entry };
}

function rank<Value>(values: Value[], search: string, textOf: (value: Value) => string, toItem: (value: Value) => PaletteItem, penalty = 0): RankedItem[] {
  return values.flatMap((value) => {
    const match = fuzzyMatch(search, textOf(value));
    return match ? [{ item: toItem(value), score: match.score - penalty }] : [];
  });
}

function bestItems(ranked: RankedItem[]): PaletteItem[] {
  return ranked
    .sort((first, second) => second.score - first.score)
    .slice(0, MAX_RESULTS)
    .map(({ item }) => item);
}

function commandItems({ commandsFor, actions }: PaletteSource, search: string): PaletteItem[] {
  const actionItems = rank(actions, search, (action) => [action.label, ...action.keywords].join(" "), (action) => ({ kind: "action", id: action.id, action }));
  return [...commandsFor(search).map((command): PaletteItem => ({ kind: "command", id: command.id, command })), ...bestItems(actionItems)];
}

function headingItems({ headings }: PaletteSource, search: string): PaletteItem[] {
  if (!search) return headings.slice(0, MAX_RESULTS).map(headingItem);
  return bestItems(rank(headings, search, (heading) => heading.title, headingItem));
}

function recentItems({ files, openTabs, entries }: PaletteSource): PaletteItem[] {
  const recent = openTabs.filter((path) => files.includes(path));
  const others = files.filter((path) => !recent.includes(path));
  const latestEntries = [...entries].sort((first, second) => (second.modified ?? "").localeCompare(first.modified ?? ""));
  return [...[...recent, ...others].map(fileItem), ...latestEntries.map(entryItem)].slice(0, MAX_RESULTS);
}

export function paletteItems(source: PaletteSource, query: string): PaletteItem[] {
  const search = query.trim();
  if (search.startsWith("/")) return commandItems(source, search.slice(1).trimStart());
  if (search.startsWith("#")) return headingItems(source, search.slice(1).trimStart());
  if (!search) return recentItems(source);
  return bestItems([
    ...rank(source.files, search, (path) => path, fileItem),
    ...rank(source.headings, search, (heading) => heading.title, headingItem, HEADING_PENALTY),
    ...rank(source.entries, search, (entry) => entry.path, entryItem, ENTRY_PENALTY),
  ]);
}
