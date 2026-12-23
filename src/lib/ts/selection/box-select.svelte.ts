import type { EntrySelection } from "./entry-selection.svelte";
import { contentPoint, PointerDrag, type DragPosition } from "./pointer-drag";
import { boxBetween, keysInBox, type Box, type ItemBox } from "./selection-box";

export class BoxSelect {
  box = $state<Box | null>(null);
  private selection: EntrySelection;
  private items: ItemBox[] = [];
  private keptKeys: string[] = [];
  private previousKeys: string[] = [];
  private drag = new PointerDrag({
    begin: ({ container }) => (this.items = this.measureItems(container)),
    update: (position) => this.selectInside(position),
    drop: () => {},
    cancel: () => this.selection.replace(this.previousKeys),
    end: () => (this.box = null),
  });

  constructor(selection: EntrySelection) {
    this.selection = selection;
  }

  press(event: PointerEvent, container: HTMLElement) {
    const addsToSelection = event.shiftKey || event.ctrlKey || event.metaKey;
    this.previousKeys = [...this.selection.keys];
    this.keptKeys = addsToSelection ? this.previousKeys : [];
    this.drag.press(event, container);
  }

  stop() {
    this.drag.stop();
  }

  private selectInside({ container, start, pointer }: DragPosition) {
    this.box = boxBetween(start, contentPoint(container, pointer));
    this.selection.replace([...this.keptKeys, ...keysInBox(this.items, this.box)]);
  }

  private measureItems(container: HTMLElement): ItemBox[] {
    const bounds = container.getBoundingClientRect();
    const offsetX = container.scrollLeft - bounds.left;
    const offsetY = container.scrollTop - bounds.top;
    return Array.from(container.querySelectorAll<HTMLElement>("[data-drive-item]")).map((element) => {
      const item = element.getBoundingClientRect();
      return {
        key: element.dataset.driveItem ?? "",
        box: {
          left: item.left + offsetX,
          top: item.top + offsetY,
          right: item.right + offsetX,
          bottom: item.bottom + offsetY,
        },
      };
    });
  }
}
