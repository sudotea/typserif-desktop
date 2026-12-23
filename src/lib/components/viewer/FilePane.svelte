<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import FileContentView from "#lib/components/file-view/FileContentView.svelte";
  import { fileIcon } from "#lib/ts/cloud-entries";

  interface Props {
    name: string;
    loadBytes: () => Promise<Uint8Array>;
    before?: Snippet;
    actions?: Snippet;
  }

  let { name, loadBytes, before, actions }: Props = $props();
</script>

<div class="flex h-full min-h-0 min-w-0 flex-1 flex-col bg-[var(--color-canvas)]">
  <div class="bar gap-2 pl-3 pr-1.5 text-xs">
    {@render before?.()}
    <Icon icon={fileIcon(name)} class="shrink-0 text-sm text-[var(--color-accent)]" />
    <span class="truncate font-medium" title={name}>{name}</span>
    <div class="flex-1"></div>
    {@render actions?.()}
  </div>
  <div class="flex min-h-0 flex-1">
    <FileContentView {name} {loadBytes} />
  </div>
</div>
