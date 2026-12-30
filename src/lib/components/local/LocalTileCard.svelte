<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { BrowseEntry } from "#lib/ts/api";
  import type { ItemSelection } from "#lib/ts/selection/entry-selection.svelte";
  import SelectCheckbox from "../drive/SelectCheckbox.svelte";
  import DeviceTagChips from "./DeviceTagChips.svelte";
  import { entryIcon, formatDate, relativeTime, syncLabel } from "#lib/ts/local-entries";
  import { localCardImages } from "#lib/ts/markdown-card-images";
  import { formatSize } from "#lib/ts/file-size";
  import PageThumbnail from "../PageThumbnail.svelte";
  import LocalStarButton from "./LocalStarButton.svelte";
  import LocalSyncBadge from "./LocalSyncBadge.svelte";

  interface Props {
    entry: BrowseEntry;
    location: string;
    thumbnail: { kind: string; data: string } | null;
    actions: Snippet<[BrowseEntry]>;
    onactivate: (entry: BrowseEntry) => void;
    oncontextmenu: (event: MouseEvent, entry: BrowseEntry) => void;
    selection: ItemSelection;
  }

  let { entry, location, thumbnail, actions, onactivate, oncontextmenu, selection }: Props = $props();

  const loadImage = $derived(localCardImages(entry.path));

  const statusLabel = $derived.by(() => {
    if (entry.cloud_linked) {
      return entry.sync_state === "pending" ? "Not synced" : `Synced ${relativeTime(entry.last_synced_at)}`;
    }
    const size = formatSize(entry.size);
    return entry.modified ? `Edited ${formatDate(entry.modified)} · ${size}` : size;
  });

  const details = $derived(location || (entry.kind === "drawing" ? `Drawing · ${statusLabel}` : statusLabel));

  const detailIcon = $derived.by(() => {
    if (location) return { icon: "mdi:folder-outline", color: "" };
    if (entry.kind === "drawing") return { icon: "mdi:draw", color: "text-orange-500" };
    if (!entry.cloud_linked) return { icon: "mdi:clock-outline", color: "" };
    return entry.sync_state === "pending"
      ? { icon: "mdi:cloud-upload", color: "text-[var(--color-accent)]" }
      : { icon: "mdi:cloud-check", color: "text-[var(--color-success)]" };
  });
</script>

<div
  class="drive-card group flex flex-col overflow-hidden {selection.selected ? 'ring-2 ring-[var(--color-accent)]' : ''}"
  role="button"
  tabindex="0"
  data-drive-item={entry.path}
  onclick={(event) => {
    if (!selection.click(event)) onactivate(entry);
  }}
  onkeydown={(event) => event.key === "Enter" && onactivate(entry)}
  oncontextmenu={(event) => oncontextmenu(event, entry)}
>
  <div class="relative flex flex-grow flex-col">
    <PageThumbnail
      {thumbnail}
      {loadImage}
      name={entry.name}
      fallbackIcon={entryIcon(entry)}
      fallbackClass={entry.kind === "document"
        ? "bg-[var(--color-accent-soft)] text-[var(--color-accent)]"
        : entry.kind === "drawing"
          ? "bg-orange-500/12 text-orange-500"
          : "bg-[var(--color-success)]/12 text-[var(--color-success)]"}
    />
    <SelectCheckbox {selection} label={entry.name} class="absolute right-2 top-2 z-10 bg-[var(--color-surface)] p-0.5 shadow-sm" />
  </div>

  <div class="flex shrink-0 flex-col gap-1 py-2 pl-3 pr-2">
    <div class="flex items-center gap-1">
      <h3 class="min-w-0 flex-1 truncate text-sm font-semibold text-[var(--color-ink)]" title={entry.name}>{entry.name}</h3>
      <LocalStarButton {entry} />
      {@render actions(entry)}
    </div>
    <div class="flex h-6 items-center gap-1.5 text-xs text-[var(--color-ink-muted)]">
      <span class="flex min-w-0 flex-1 items-center gap-1.5" title={entry.cloud_linked ? syncLabel(entry) : details}>
        <Icon icon={detailIcon.icon} class="shrink-0 text-sm {detailIcon.color}" />
        <span class="truncate">{details}</span>
      </span>
      {#if location}<LocalSyncBadge {entry} />{/if}
    </div>
    <DeviceTagChips path={entry.path} />
  </div>
</div>
