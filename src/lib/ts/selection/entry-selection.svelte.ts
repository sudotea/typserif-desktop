export interface ItemSelection {
  selected: boolean;
  selecting: boolean;
  click: (event: MouseEvent) => boolean;
  toggle: () => void;
}

export class EntrySelection {
  keys = $state<Set<string>>(new Set());
  private anchor: string | null = null;

  get count() {
    return this.keys.size;
  }

  get active() {
    return this.keys.size > 0;
  }

  has(key: string) {
    return this.keys.has(key);
  }

  clear() {
    if (this.keys.size > 0) this.keys = new Set();
    this.anchor = null;
  }

  toggle(key: string) {
    const next = new Set(this.keys);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    this.keys = next;
    this.anchor = key;
  }

  selectRange(key: string, ordered: string[]) {
    const start = this.anchor ? ordered.indexOf(this.anchor) : -1;
    const end = ordered.indexOf(key);
    if (start === -1 || end === -1) {
      this.toggle(key);
      return;
    }
    const [from, to] = start < end ? [start, end] : [end, start];
    this.keys = new Set([...this.keys, ...ordered.slice(from, to + 1)]);
  }

  selectAll(ordered: string[]) {
    this.keys = new Set(ordered);
    this.anchor = ordered[0] ?? null;
  }

  replace(keys: string[]) {
    const next = new Set(keys);
    if (next.size === this.keys.size && keys.every((key) => this.keys.has(key))) return;
    this.keys = next;
    this.anchor = keys[0] ?? null;
  }

  retain(available: Set<string>) {
    const kept = [...this.keys].filter((key) => available.has(key));
    if (kept.length !== this.keys.size) this.keys = new Set(kept);
  }

  private handleClick(event: MouseEvent, key: string, ordered: () => string[]) {
    if (event.shiftKey) {
      this.selectRange(key, ordered());
      return true;
    }
    if (event.ctrlKey || event.metaKey || this.active) {
      this.toggle(key);
      return true;
    }
    return false;
  }

  itemSelection(key: string, ordered: () => string[]): ItemSelection {
    return {
      selected: this.keys.has(key),
      selecting: this.keys.size > 0,
      click: (event) => this.handleClick(event, key, ordered),
      toggle: () => this.toggle(key),
    };
  }
}
