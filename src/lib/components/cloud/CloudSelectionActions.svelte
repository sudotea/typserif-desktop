<script lang="ts">
  import { describeItems } from "#lib/ts/bulk";
  import { allStarred, deleteEntries, isOwned, isStarrable, moveEntries, setStarred } from "#lib/ts/cloud-bulk";
  import type { CloudEntry } from "#lib/ts/cloud-entries";
  import { trashKeepsItems } from "#lib/ts/page/cloud-delete";
  import type { EntrySelection } from "#lib/ts/selection/entry-selection.svelte";
  import ConfirmModal from "../ConfirmModal.svelte";
  import SelectionBar from "../drive/SelectionBar.svelte";
  import CloudFolderPicker from "./CloudFolderPicker.svelte";

  interface Props {
    selection: EntrySelection;
    entries: CloudEntry[];
    rootLabel: string;
  }

  let { selection, entries, rootLabel }: Props = $props();

  let busy = $state(false);
  let dialog = $state<"move" | "delete" | null>(null);

  const ownedEntries = $derived(entries.filter(isOwned));

  async function run(action: () => Promise<void>) {
    busy = true;
    dialog = null;
    await action();
    busy = false;
    selection.clear();
  }

  async function requestDelete() {
    const chosen = ownedEntries;
    busy = true;
    const canUndo = await trashKeepsItems();
    busy = false;
    if (canUndo) await run(() => deleteEntries(chosen, true));
    else dialog = "delete";
  }

  async function toggleStars() {
    busy = true;
    await setStarred(entries, !allStarred(entries));
    busy = false;
  }
</script>

{#if entries.length > 0}
  <SelectionBar
    count={entries.length}
    canChange={ownedEntries.length > 0}
    canStar={entries.some(isStarrable)}
    starred={allStarred(entries)}
    {busy}
    onmove={() => (dialog = "move")}
    onstar={toggleStars}
    ondelete={requestDelete}
    onclear={() => selection.clear()}
  />
{/if}

{#if dialog === "move"}
  <CloudFolderPicker
    entries={ownedEntries}
    {rootLabel}
    onpick={(folderId) => run(() => moveEntries(ownedEntries, folderId))}
    onclose={() => (dialog = null)}
  />
{:else if dialog === "delete"}
  <ConfirmModal
    title="Delete items"
    message="Delete {describeItems(ownedEntries)} from your drive for good? Folders are deleted with everything inside them."
    onconfirm={() => run(() => deleteEntries(ownedEntries, false))}
    onclose={() => (dialog = null)}
  />
{/if}
