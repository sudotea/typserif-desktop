<script lang="ts">
  import Icon from "@iconify/svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import * as api from "#lib/ts/api";
  import { closeFilePage, type OpenFile } from "#lib/ts/file-page.svelte";
  import { downloadCloudFile, setError } from "#lib/ts/state.svelte";
  import FilePane from "./FilePane.svelte";

  let { file }: { file: OpenFile } = $props();

  async function showInFolder(path: string) {
    try {
      await revealItemInDir(await api.absolutePath(path));
    } catch (error) {
      setError(error);
    }
  }
</script>

{#snippet backButton()}
  <button class="btn btn-ghost px-2" onclick={closeFilePage}>
    <Icon icon="ph:arrow-left" />
    {file.cloudId ? "Cloud" : "Files"}
  </button>
{/snippet}

{#snippet fileActions()}
  {#if file.localPath}
    {const path = $derived(file.localPath)}
    <button class="btn btn-ghost" onclick={() => showInFolder(path)}>
      <Icon icon="ph:folder-open" />
      Show in folder
    </button>
  {:else if file.cloudId}
    {const fileId = $derived(file.cloudId)}
    <button class="btn btn-ghost" onclick={() => downloadCloudFile(fileId, file.name)}>
      <Icon icon="ph:download-simple" />
      Add to shared assets
    </button>
  {/if}
{/snippet}

<FilePane name={file.name} loadBytes={file.loadBytes} before={backButton} actions={fileActions} />
