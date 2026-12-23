<script lang="ts">
  import { onDestroy, untrack, type Snippet } from "svelte";
  import { BoxSelect } from "#lib/ts/selection/box-select.svelte";
  import type { EntrySelection } from "#lib/ts/selection/entry-selection.svelte";
  import type { ItemDrag } from "#lib/ts/selection/item-drag.svelte";
  import DragLabel from "./DragLabel.svelte";
  import SelectionBox from "./SelectionBox.svelte";

  interface Props {
    selection: EntrySelection;
    itemDrag: ItemDrag;
    keys: string[];
    place: string;
    enabled: boolean;
    describe: (keys: string[]) => string;
    oncontextmenu?: (event: MouseEvent) => void;
    children: Snippet;
  }

  let { selection, itemDrag, keys, place, enabled, describe, oncontextmenu, children }: Props = $props();

  const CONTROLS = "button, a, input, select, textarea, label, [data-keep-selection]";

  const boxSelect = untrack(() => new BoxSelect(selection));

  function stopDragging() {
    boxSelect.stop();
    itemDrag.stop();
  }

  onDestroy(stopDragging);

  $effect(() => {
    void place;
    untrack(() => {
      stopDragging();
      selection.clear();
    });
  });

  $effect(() => {
    const available = new Set(enabled ? keys : []);
    untrack(() => selection.retain(available));
  });

  function handlePress(event: PointerEvent) {
    if (!enabled || event.button !== 0 || event.pointerType === "touch") return;
    const container = event.currentTarget as HTMLElement;
    const pressed = event.target as HTMLElement;
    if (pressed.closest(CONTROLS)) return;
    if (event.clientX >= container.getBoundingClientRect().left + container.clientWidth) return;

    const item = pressed.closest<HTMLElement>("[data-drive-item]");
    if (item) itemDrag.press(event, container, item.dataset.driveItem ?? "");
    else boxSelect.press(event, container);
  }

  function clearOnBackground(event: MouseEvent) {
    if (!(event.target as HTMLElement).closest(`[data-drive-item], ${CONTROLS}`)) selection.clear();
  }

  function handleKeys(event: KeyboardEvent) {
    if (!enabled || document.querySelector('[role="dialog"]')) return;
    if ((event.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) return;
    if (event.key === "Escape") selection.clear();
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
      event.preventDefault();
      selection.selectAll(keys);
    }
  }
</script>

<svelte:window onkeydown={handleKeys} />

<div
  class="scroll-thin relative h-full overflow-y-auto bg-[var(--color-surface-muted)] px-6 py-6 lg:px-10
    {selection.active ? 'pb-24' : ''} {boxSelect.box || itemDrag.pointer ? 'select-none' : ''}"
  role="presentation"
  onpointerdown={handlePress}
  onclick={clearOnBackground}
  ondragstart={(event) => event.preventDefault()}
  {oncontextmenu}
>
  {#if boxSelect.box}
    <SelectionBox box={boxSelect.box} />
  {/if}
  {@render children()}
</div>

{#if itemDrag.pointer}
  <DragLabel pointer={itemDrag.pointer} label={describe(itemDrag.keys)} />
{/if}
