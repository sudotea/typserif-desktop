<script lang="ts">
  import type { BrowseEntry } from "#lib/ts/api";
  import { describeItems } from "#lib/ts/bulk";
  import { allStarred, deleteEntries, isStarrable, moveEntries, setStarred } from "#lib/ts/local-bulk";
  import type { EntrySelection } from "#lib/ts/selection/entry-selection.svelte";
  import { app } from "#lib/ts/state.svelte";
  import ConfirmModal from "../ConfirmModal.svelte";
  import SelectionBar from "../drive/SelectionBar.svelte";
  import FolderPickerModal from "./FolderPickerModal.svelte";

  let { selection, entries }: { selection: EntrySelection; entries: BrowseEntry[] } = $props();

  let busy = $state(false);
  let dialog = $state<"move" | "delete" | null>(null);

  async function run(action: () => Promise<void>) {
    busy = true;
    dialog = null;
    await action();
    busy = false;
    selection.clear();
  }
</script>

{#if entries.length > 0}
  <SelectionBar
    count={entries.length}
    canStar={entries.some(isStarrable)}
    starred={allStarred(entries)}
    {busy}
    onmove={() => (dialog = "move")}
    onstar={() => setStarred(entries, !allStarred(entries))}
    ondelete={() => (dialog = "delete")}
    onclear={() => selection.clear()}
  />
{/if}

{#if dialog === "move"}
  <FolderPickerModal
    title="Move {entries.length} {entries.length === 1 ? 'item' : 'items'}"
    icon="mdi:folder-move-outline"
    confirmLabel="Move here"
    start={app.currentDir}
    excluded={entries.map((entry) => entry.path)}
    onpick={(destination) => run(() => moveEntries(entries, destination))}
    onclose={() => (dialog = null)}
  />
{:else if dialog === "delete"}
  <ConfirmModal
    title="Delete items"
    message="Delete {describeItems(entries)} from this device? Folders are deleted with everything inside them."
    onconfirm={() => run(() => deleteEntries(entries))}
    onclose={() => (dialog = null)}
  />
{/if}
