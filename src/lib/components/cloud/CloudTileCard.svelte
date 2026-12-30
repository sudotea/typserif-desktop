<script lang="ts">
  import Icon from "@iconify/svelte";
  import TagChips from "./TagChips.svelte";
  import { fileIcon, formatShortDate, isFontName, type CloudEntry } from "#lib/ts/cloud-entries";
  import type { CardImageLoader } from "#lib/ts/markdown-card-images";
  import type { ItemSelection } from "#lib/ts/selection/entry-selection.svelte";
  import SelectCheckbox from "../drive/SelectCheckbox.svelte";
  import CloudSyncBadge from "./CloudSyncBadge.svelte";
  import PageThumbnail from "../PageThumbnail.svelte";
  import { fromAction } from "svelte/attachments";
  import { whenVisible } from "#lib/ts/when-visible";

  interface Props {
    entry: CloudEntry;
    thumbnail: { kind: string; data: string } | null;
    loadImage?: CardImageLoader;
    onvisible: (entry: CloudEntry) => void;
    onmenu: (entry: CloudEntry, x: number, y: number) => void;
    selection?: ItemSelection;
  }

  let { entry, thumbnail, loadImage, onvisible, onmenu, selection }: Props = $props();

  const isDocument = $derived(entry.kind === "document" || entry.kind === "drawing");
  const placeholderIcon = $derived(entry.kind === "drawing" ? "mdi:draw" : isDocument ? "ph:file-text" : fileIcon(entry.name));
  const dateLabel = $derived(
    `${isDocument ? "Edited" : "Uploaded"} ${formatShortDate(entry.modified)}`,
  );
  const detailLabel = $derived.by(() => {
    const parts = entry.kind === "drawing" ? ["Drawing", dateLabel] : [dateLabel];
    if (isDocument && !["Document", "Drawing"].includes(entry.detail)) parts.push(entry.detail);
    return parts.join(" · ");
  });
  const detailIcon = $derived.by(() => {
    if (entry.kind === "drawing") return "mdi:draw";
    if (isDocument) return "mdi:clock-outline";
    return isFontName(entry.name) ? "mdi:format-font" : "mdi:image-outline";
  });

  function openMenuFromButton(event: MouseEvent) {
    event.stopPropagation();
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    onmenu(entry, bounds.right - 208, bounds.bottom + 4);
  }

  function openMenuAtCursor(event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    onmenu(entry, event.clientX, event.clientY);
  }
</script>

<div
  class="drive-card group flex flex-col overflow-hidden
    {entry.syncState === 'pending' ? 'border-[var(--color-accent)]/50' : ''}
    {selection?.selected ? 'ring-2 ring-[var(--color-accent)]' : ''}"
  role="button"
  tabindex="0"
  data-drive-item={entry.key}
  onclick={(event) => {
    if (!selection?.click(event)) entry.open();
  }}
  onkeydown={(event) => event.key === "Enter" && entry.open()}
  oncontextmenu={openMenuAtCursor}
  {@attach fromAction(whenVisible, () => () => onvisible(entry))}
>
  <div class="relative flex flex-grow flex-col">
    <PageThumbnail
      {thumbnail}
      {loadImage}
      name={entry.name}
      fallbackIcon={placeholderIcon}
      fallbackClass={entry.kind === "drawing"
        ? "bg-orange-500/12 text-orange-500"
        : isDocument
          ? "bg-[var(--color-accent-soft)] text-[var(--color-accent)]"
          : "bg-[var(--color-success)]/12 text-[var(--color-success)]"}
    />
    {#if entry.syncState}
      <span class="absolute left-2 top-2">
        <CloudSyncBadge syncState={entry.syncState} />
      </span>
    {/if}
    {#if selection}
      <SelectCheckbox {selection} label={entry.name} class="absolute right-2 top-2 z-10 bg-[var(--color-surface)] p-0.5 shadow-sm" />
    {/if}
  </div>

  <div class="flex shrink-0 flex-col gap-1 py-2 pl-3 pr-2">
    <div class="flex items-center gap-1">
      <h3 class="min-w-0 flex-1 truncate text-sm font-semibold text-[var(--color-ink)]" title={entry.name}>{entry.name}</h3>
      <button
        class="icon-btn shrink-0"
        aria-label="{entry.kind === 'drawing' ? 'Drawing' : isDocument ? 'Document' : 'File'} actions"
        onclick={openMenuFromButton}
        onkeydown={(event) => event.stopPropagation()}
      >
        <Icon icon="mdi:dots-vertical" class="text-lg" />
      </button>
    </div>
    <div class="flex h-6 items-center gap-1.5 text-xs text-[var(--color-ink-muted)]">
      <Icon icon={detailIcon} class="shrink-0 text-sm {entry.kind === 'drawing' ? 'text-orange-500' : ''}" />
      <span class="min-w-0 flex-1 truncate">{detailLabel}</span>
    </div>
    <TagChips kind={entry.kind === "drawing" ? "document" : entry.kind} id={entry.id} />
  </div>
</div>
