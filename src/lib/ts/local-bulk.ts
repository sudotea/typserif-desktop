import * as api from "./api";
import type { BrowseEntry } from "./api";
import { describeItems, reportFailures, runForEach } from "./bulk";
import { library } from "./library.svelte";
import { refreshEntries } from "./state.svelte";
import { showToast } from "./toasts.svelte";

export function isStarrable(entry: BrowseEntry) {
  return entry.kind !== "file" && entry.kind !== "drawing";
}

export function allStarred(entries: BrowseEntry[]) {
  const starrable = entries.filter(isStarrable);
  return starrable.length > 0 && starrable.every((entry) => library.isStarred(entry.path));
}

export function setStarred(entries: BrowseEntry[], starred: boolean) {
  for (const entry of entries.filter(isStarrable)) {
    if (library.isStarred(entry.path) !== starred) library.toggleStar({ path: entry.path, kind: entry.kind });
  }
}

function parentOf(path: string) {
  return path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "";
}

function withoutNested(entries: BrowseEntry[]) {
  return entries.filter((entry) => !entries.some((other) => entry.path.startsWith(`${other.path}/`)));
}

export function canMoveInto(paths: string[], destination: string) {
  return !paths.some((path) => destination === path || destination.startsWith(`${path}/`));
}

export async function deleteEntries(entries: BrowseEntry[]) {
  const failures = await runForEach(withoutNested(entries), async (entry) => {
    await api.deleteEntry(entry.path);
    library.removed(entry.path);
  });
  await refreshEntries();
  reportFailures(failures, "deleted");
}

async function movePath(path: string, destination: string) {
  const movedPath = await api.moveEntry(path, destination);
  library.moved(path, movedPath);
  return movedPath;
}

export async function moveEntries(entries: BrowseEntry[], destination: string) {
  const movable = withoutNested(entries).filter((entry) => parentOf(entry.path) !== destination);
  const moved: { name: string; path: string; origin: string }[] = [];
  const failures = await runForEach(movable, async (entry) => {
    const path = await movePath(entry.path, destination);
    moved.push({ name: entry.name, path, origin: parentOf(entry.path) });
  });
  await refreshEntries();
  reportFailures(failures, "moved");
  if (moved.length === 0) return;

  showToast({
    message: `${describeItems(moved)} moved`,
    actionLabel: "Undo",
    action: async () => {
      const undoFailures = await runForEach(moved, (item) => movePath(item.path, item.origin));
      await refreshEntries();
      reportFailures(undoFailures, "moved back");
    },
  });
}
