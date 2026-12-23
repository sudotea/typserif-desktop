<script lang="ts">
  import Icon from "@iconify/svelte";
  import { untrack } from "svelte";
  import type { CloudEntry } from "#lib/ts/cloud-entries";
  import { folderIconStyle } from "#lib/ts/folder-colors";
  import { app, cloudBreadcrumbs } from "#lib/ts/state.svelte";
  import Modal from "../Modal.svelte";

  interface Props {
    entries: CloudEntry[];
    rootLabel: string;
    onpick: (folderId: string | null) => void;
    onclose: () => void;
  }

  let { entries, rootLabel, onpick, onclose }: Props = $props();

  let trail = $state(untrack(() => cloudBreadcrumbs().map(({ id, name }) => ({ id, name }))));

  const currentId = $derived(trail.at(-1)?.id ?? null);
  const movedFolderIds = $derived(new Set(entries.filter((entry) => entry.kind === "folder").map((entry) => entry.id)));
  const folders = $derived(
    app.cloudFolderTree.filter((folder) => (folder.parent_id ?? null) === currentId && !movedFolderIds.has(folder.id)),
  );
  const alreadyHere = $derived(entries.every((entry) => entry.folderId === currentId));
</script>

<Modal title="Move {entries.length} {entries.length === 1 ? 'item' : 'items'}" icon="mdi:folder-move-outline" {onclose}>
  <nav class="mb-2 flex flex-wrap items-center gap-1 text-xs text-[var(--color-ink-muted)]" aria-label="Folder path">
    <button class="rounded px-1.5 py-0.5 hover:text-[var(--color-ink)]" onclick={() => (trail = [])}>{rootLabel}</button>
    {#each trail as folder, index (folder.id)}
      <span class="opacity-50">/</span>
      <button class="max-w-40 truncate rounded px-1.5 py-0.5 hover:text-[var(--color-ink)]" onclick={() => (trail = trail.slice(0, index + 1))}>{folder.name}</button>
    {/each}
  </nav>
  <div class="max-h-72 overflow-y-auto rounded-lg border border-[var(--color-line)]">
    {#each folders as folder (folder.id)}
      <button
        class="flex w-full items-center gap-2 border-b border-[var(--color-line)] px-3 py-2 text-left text-sm last:border-b-0 hover:bg-[var(--color-surface-sunken)]"
        onclick={() => (trail = [...trail, { id: folder.id, name: folder.name }])}
      >
        <Icon icon="mdi:folder" class="text-lg" style={folderIconStyle(folder.color)} />
        <span class="flex-1 truncate">{folder.name}</span>
        <Icon icon="mdi:chevron-right" class="text-[var(--color-ink-muted)]" />
      </button>
    {:else}
      <p class="px-3 py-4 text-center text-xs text-[var(--color-ink-muted)]">No folders here</p>
    {/each}
  </div>

  {#snippet footer()}
    <button class="btn btn-ghost" onclick={onclose}>Cancel</button>
    <button class="btn btn-primary" disabled={alreadyHere} onclick={() => onpick(currentId)}>Move here</button>
  {/snippet}
</Modal>
