<script lang="ts">
  import Icon from "@iconify/svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import BackupCard from "./BackupCard.svelte";
  import RecentCard from "./RecentCard.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import type { GeneralDraft } from "#lib/ts/settings/general-draft.svelte";

  let { general, fieldClass }: { general: GeneralDraft; fieldClass: string } = $props();

  const autosaveOptions = [
    { value: 0, label: "Off" },
    { value: 5, label: "5 seconds" },
    { value: 10, label: "10 seconds" },
    { value: 15, label: "15 seconds" },
  ];

  async function browse() {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      general.values.workspace_root = selected;
    }
  }
</script>

<SettingsHeader title="Files" description="Where Typserif Desktop keeps your work and when it saves." icon="ph:folder" />
<div class="flex flex-col gap-4">
  <SettingsCard>
    <SettingsRow label="Workspace folder" description="Projects and documents are stored as plain files here." stacked>
      <input class="{fieldClass} flex-1" bind:value={general.values.workspace_root} />
      <button
        class="btn btn-secondary h-8"
        onclick={browse}
      >
        <Icon icon="ph:folder-open" />
        Browse
      </button>
    </SettingsRow>
    <SettingsRow
      label="Autosave"
      description="Saves the open file after you stop typing. Cloud-linked files always save every few seconds because they sync live."
    >
      <select class={fieldClass} bind:value={general.values.autosave_seconds}>
        {#each autosaveOptions as option}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    </SettingsRow>
  </SettingsCard>
  <RecentCard />
  <BackupCard />
</div>
