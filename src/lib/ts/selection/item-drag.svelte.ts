import type { EntrySelection } from "./entry-selection.svelte";
import { PointerDrag, type DragPosition } from "./pointer-drag";
import type { Point } from "./selection-box";

interface DropRules {
  canDrop: (keys: string[], target: string) => boolean;
  drop: (keys: string[], target: string) => void;
}

export class ItemDrag {
  keys = $state<string[]>([]);
  target = $state<string | null>(null);
  pointer = $state<Point | null>(null);
  private selection: EntrySelection;
  private rules: DropRules;
  private pressedKey = "";
  private drag = new PointerDrag({
    begin: () => (this.keys = this.draggedKeys()),
    update: (position) => this.follow(position),
    drop: () => {
      if (this.target !== null) this.rules.drop([...this.keys], this.target);
    },
    cancel: () => {},
    end: () => {
      this.keys = [];
      this.target = null;
      this.pointer = null;
    },
  });

  constructor(selection: EntrySelection, rules: DropRules) {
    this.selection = selection;
    this.rules = rules;
  }

  press(event: PointerEvent, container: HTMLElement, key: string) {
    this.pressedKey = key;
    this.drag.press(event, container);
  }

  stop() {
    this.drag.stop();
  }

  private draggedKeys() {
    return this.selection.has(this.pressedKey) ? [...this.selection.keys] : [this.pressedKey];
  }

  private follow({ container, pointer }: DragPosition) {
    this.pointer = pointer;
    const element = document.elementFromPoint(pointer.x, pointer.y)?.closest<HTMLElement>("[data-drop-target]");
    const target = element && container.contains(element) ? (element.dataset.dropTarget ?? "") : null;
    this.target = target !== null && this.rules.canDrop(this.keys, target) ? target : null;
  }
}
