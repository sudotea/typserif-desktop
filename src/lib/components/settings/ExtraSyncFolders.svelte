<script lang="ts">
  import Icon from "@iconify/svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import SettingsRow from "./SettingsRow.svelte";
  import type { SyncFolderDraft } from "#lib/ts/settings/sync-folder-draft.svelte";

  let { draft, disabled }: { draft: SyncFolderDraft; disabled: boolean } = $props();

  async function chooseFolders() {
    const chosen = await open({ directory: true, multiple: true, title: "Choose folders to keep in sync" });
    if (chosen?.length) draft.addExtras(chosen);
  }
</script>

<SettingsRow
  label="More folders"
  description="Folders anywhere on this computer. Each one becomes a folder with the same name in your drive. If you remove one here, its files stay where they are and the web copy is downloaded into the main sync folder."
  stacked
>
  <div class="flex w-full flex-col gap-2">
    {#each draft.extras as folder (folder.location)}
      <div class="flex items-center gap-3 rounded-md border border-[var(--color-line)] px-3 py-2">
        <Icon icon={folder.available ? "ph:folder-simple" : "ph:folder-simple-dashed"} class="shrink-0 text-base text-[var(--color-accent)]" />
        <div class="min-w-0 flex-1">
          <p class="truncate text-[13px] font-medium">{folder.name}</p>
          <p class="truncate text-xs text-[var(--color-ink-muted)]" title={folder.location}>{folder.location}</p>
          {#if !folder.available}
            <p class="text-xs text-[var(--color-danger)]">Not available. Your drive is not synced until you connect the disk or remove this folder.</p>
          {/if}
        </div>
        {#if draft.isUnsaved(folder)}
          <span class="chip shrink-0 bg-[var(--color-accent-soft)] text-[var(--color-accent)]">Not saved yet</span>
        {/if}
        <button class="icon-btn icon-btn-sm" {disabled} title="Stop syncing this folder" aria-label="Stop syncing {folder.name}" onclick={() => draft.removeExtra(folder)}>
          <Icon icon="ph:x" class="text-xs" />
        </button>
      </div>
    {/each}
    <button class="btn btn-secondary self-start" {disabled} onclick={chooseFolders}>
      <Icon icon="ph:plus" /> Add folders
    </button>
  </div>
</SettingsRow>
