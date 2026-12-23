<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount, untrack } from "svelte";
  import ExtraSyncFolders from "./ExtraSyncFolders.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import FolderPickerModal from "../local/FolderPickerModal.svelte";
  import { app, refreshEntries, setError } from "#lib/ts/state.svelte";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { DEFAULT_MIRROR_FOLDER, describeReport, onMirrorFinished, runMirrorNow } from "#lib/ts/mirror";
  import type { SyncFolderDraft } from "#lib/ts/settings/sync-folder-draft.svelte";

  let { draft, saving }: { draft: SyncFolderDraft; saving: boolean } = $props();

  let syncing = $state(false);
  let picking = $state(false);

  const accountKey = $derived(app.account ? `${app.settings?.server_url}#${app.account.email}` : "");
  const status = $derived(draft.status);
  const spinning = $derived(syncing || status?.running === true);

  async function syncNow() {
    syncing = true;
    try {
      await runMirrorNow();
      await draft.refresh();
    } catch (error) {
      setError(error);
    }
    syncing = false;
  }

  function pickFolder(chosen: string) {
    picking = false;
    if (chosen) draft.folder = chosen;
  }

  $effect(() => {
    const shownAccount = accountKey;
    untrack(() => draft.showAccount(shownAccount).catch(setError));
  });

  onMount(() => {
    const stop = onMirrorFinished(() => {
      draft.refresh().catch(setError);
      refreshEntries();
    });
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });
</script>

<SettingsCard title={app.account ? `Sync folder for ${app.account.email}` : "Sync folder"}>
  <SettingsRow
    label="Keep a folder in sync with Typserif"
    description="Each account has its own sync folder, which syncs while you use that account. Your documents, projects and drawings are kept in this workspace folder in the same folders as the web drive. Team spaces go in Teams and items shared with you in Shared with me. Renames, moves and deletions are copied both ways. Things deleted on the web go to the hidden .typserif-trash folder here, and things deleted in this app go to the trash on the web. Files renamed or moved in other apps are recognised, and you are asked about files that go missing. Do the same on each device to keep them all in step."
  >
    <ToggleSwitch label="Keep a folder in sync with Typserif" checked={draft.enabled} disabled={saving || !status || !app.account} onchange={(on) => (draft.enabled = on)} />
  </SettingsRow>
  <SettingsRow label="Folder" description="Any folder inside the workspace, such as Typserif or Writing/Cloud. It is created when needed, and cannot be shared with another account." stacked>
    <div class="flex w-full flex-col gap-1">
      <div class="flex w-full gap-2">
        <input class="field min-w-0 flex-1" disabled={saving} bind:value={draft.folder} placeholder={DEFAULT_MIRROR_FOLDER} />
        <button class="btn btn-secondary" disabled={saving} onclick={() => (picking = true)}>
          <Icon icon="ph:folder-open" /> Choose
        </button>
        <button class="btn btn-secondary" disabled={!status?.folder || saving || spinning || draft.changed} onclick={syncNow}>
          <Icon icon={spinning ? "ph:circle-notch" : "ph:arrows-clockwise"} class={spinning ? "animate-spin" : ""} />
          Sync now
        </button>
      </div>
      {#if status?.last_report}
        <p class="mt-1 text-[11px] text-[var(--color-ink-muted)]">
          Last sync {new Date(status.last_run_at ?? "").toLocaleString()}: {describeReport(status.last_report)}.
        </p>
        {#if status.last_report.missing.length > 0}
          <button class="btn btn-secondary mt-1 self-start" onclick={() => (dialogs.current = { kind: "missing-files" })}>
            <Icon icon="ph:question" /> Review missing files
          </button>
        {/if}
        {#each status.last_report.problems.slice(0, 5) as problem (problem)}
          <p class="text-[11px] text-[var(--color-danger)]">{problem}</p>
        {/each}
      {/if}
    </div>
  </SettingsRow>
  {#if draft.enabled}
    <ExtraSyncFolders {draft} disabled={saving} />
  {/if}
</SettingsCard>

{#if picking}
  <FolderPickerModal
    title="Choose the sync folder"
    icon="mdi:folder-sync"
    confirmLabel="Use this folder"
    start={status?.folder ?? ""}
    allowStart
    allowRoot={false}
    onpick={pickFolder}
    onclose={() => (picking = false)}
  />
{/if}
