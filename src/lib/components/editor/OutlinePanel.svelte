<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import Icon from "@iconify/svelte";
  import { parseOutline, type OutlineEntry } from "#lib/ts/editor/outline";
  import { OutlineDrag } from "#lib/ts/editor/outline-drag.svelte";

  interface Props {
    content: string;
    filePath: string;
    view: EditorView | null;
    onjump: (offset: number) => void;
  }

  let { content, filePath, view, onjump }: Props = $props();

  const REFRESH_DELAY_MS = 200;
  const COLLAPSED_KEY = "outline-collapsed";
  const MIN_HEIGHT = 80;
  const MAX_HEIGHT = 600;

  let entries = $state.raw<OutlineEntry[]>([]);
  let collapsed = $state(localStorage.getItem(COLLAPSED_KEY) === "true");
  let panelHeight = $state(200);
  let topDepth = $derived(Math.min(...entries.map((entry) => entry.depth)));

  const drag = new OutlineDrag({ view: () => view, filePath: () => filePath, entries: () => entries });

  function moveWithKeys(event: KeyboardEvent, entry: OutlineEntry) {
    if (!event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
    event.preventDefault();
    drag.moveBeside(entry, event.key === "ArrowUp" ? "up" : "down");
  }

  function dropLine(entry: OutlineEntry, next: OutlineEntry | undefined) {
    if (drag.isLineAbove(entry)) return "shadow-[inset_0_2px_0_var(--color-accent)]";
    return drag.isLineBelow(next) ? "shadow-[inset_0_-2px_0_var(--color-accent)]" : "";
  }

  $effect(() => {
    const text = content;
    const path = filePath;
    const timer = setTimeout(() => (entries = parseOutline(text, path)), REFRESH_DELAY_MS);
    return () => clearTimeout(timer);
  });

  function toggle() {
    collapsed = !collapsed;
    localStorage.setItem(COLLAPSED_KEY, String(collapsed));
  }

  function startResize(event: PointerEvent) {
    event.preventDefault();
    const handle = event.currentTarget as HTMLElement;
    const startY = event.clientY;
    const startHeight = panelHeight;
    handle.setPointerCapture(event.pointerId);
    handle.onpointermove = (move) => {
      panelHeight = Math.max(MIN_HEIGHT, Math.min(MAX_HEIGHT, startHeight - (move.clientY - startY)));
    };
    handle.onpointerup = () => {
      handle.onpointermove = null;
      handle.onpointerup = null;
    };
  }
</script>

<div class="flex shrink-0 flex-col border-t border-[var(--color-line)]">
  {#if !collapsed}
    <button type="button" aria-label="Resize outline" class="h-1.5 w-full cursor-ns-resize touch-none hover:bg-[var(--color-accent-soft)]" onpointerdown={startResize}></button>
  {/if}
  <div class="flex items-center justify-between py-1 pl-3 pr-1.5">
    <span class="section-label">Outline</span>
    <button class="icon-btn icon-btn-sm" aria-label={collapsed ? "Expand outline" : "Collapse outline"} title={collapsed ? "Expand outline" : "Collapse outline"} onclick={toggle}>
      <Icon icon={collapsed ? "ph:caret-up" : "ph:caret-down"} class="text-sm" />
    </button>
  </div>
  {#if !collapsed}
    <div class="scroll-thin overflow-y-auto pb-1" style="height: {panelHeight}px">
      {#each entries as entry, index (entry.offset)}
        <button
          draggable={view !== null}
          class="{drag.dragged === entry.offset ? 'opacity-40' : ''} {dropLine(entry, entries[index + 1])} w-full truncate py-1 pr-2 text-left text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)] hover:text-[var(--color-ink)]"
          style="padding-left: {0.75 + (entry.depth - topDepth) * 0.75}rem"
          title="{entry.title} (drag, or Alt and an arrow key, to move the section)"
          onclick={() => onjump(entry.offset)}
          onkeydown={(event) => moveWithKeys(event, entry)}
          ondragstart={(event) => drag.start(event, entry)}
          ondragover={(event) => drag.over(event, entry, entries[index + 1])}
          ondrop={(event) => drag.drop(event)}
          ondragend={() => drag.end()}
        >
          {entry.title}
        </button>
      {:else}
        <p class="px-3 py-1 text-xs text-[var(--color-ink-muted)]">No headings found.</p>
      {/each}
    </div>
  {/if}
</div>
