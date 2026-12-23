import { readStoredPreference, writeStoredPreference } from "#lib/ts/view-filters";
import type { EntryKind } from "#lib/ts/api";

export interface LibraryItem {
  path: string;
  kind: EntryKind;
}

const RECENT_KEY = "recent-items";
const SHOW_RECENT_KEY = "show-recent-items";
const STARRED_KEY = "starred-items";
const MAX_RECENT = 5;

class Library {
  recent = $state<LibraryItem[]>(readStoredPreference(RECENT_KEY, []));
  showRecent = $state<boolean>(readStoredPreference(SHOW_RECENT_KEY, true));
  starred = $state<LibraryItem[]>(readStoredPreference(STARRED_KEY, []));

  opened(item: LibraryItem) {
    this.recent = [item, ...this.recent.filter((other) => other.path !== item.path)].slice(0, MAX_RECENT);
    this.save();
  }

  isStarred(path: string) {
    return this.starred.some((item) => item.path === path);
  }

  toggleStar(item: LibraryItem) {
    this.starred = this.isStarred(item.path)
      ? this.starred.filter((other) => other.path !== item.path)
      : [...this.starred, item];
    this.save();
  }

  moved(from: string, to: string) {
    const relocate = (item: LibraryItem) => {
      if (item.path === from) return { ...item, path: to };
      return item.path.startsWith(`${from}/`) ? { ...item, path: to + item.path.slice(from.length) } : item;
    };
    this.recent = this.recent.map(relocate);
    this.starred = this.starred.map(relocate);
    this.save();
  }

  setShowRecent(shown: boolean) {
    this.showRecent = shown;
    writeStoredPreference(SHOW_RECENT_KEY, shown);
  }

  clearRecent() {
    this.recent = [];
    this.save();
  }

  removed(path: string) {
    const remains = (item: LibraryItem) => item.path !== path && !item.path.startsWith(`${path}/`);
    this.recent = this.recent.filter(remains);
    this.starred = this.starred.filter(remains);
    this.save();
  }

  private save() {
    writeStoredPreference(RECENT_KEY, this.recent);
    writeStoredPreference(STARRED_KEY, this.starred);
  }
}

export const library = new Library();
