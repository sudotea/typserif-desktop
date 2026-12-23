<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { isPdfPath } from "#lib/ts/api";
  import { isMarkdownPath } from "#lib/ts/editor/file-kind";
  import { canOpenRecent, linkedPath, loadLinkedItems, openRecent } from "#lib/ts/page/recent-actions";
  import { fetchRecent, type RecentItem } from "#lib/ts/recent";
  import EmptyState from "../drive/EmptyState.svelte";

  let { oncloneproject }: { oncloneproject: (projectId: string, name: string) => void } = $props();

  let items = $state<RecentItem[]>([]);
  let loading = $state(true);
  const shownItems = $derived(items.filter(canOpenRecent));

  onMount(async () => {
    const [recent] = await Promise.all([fetchRecent(), loadLinkedItems()]);
    items = recent;
    loading = false;
  });

  function itemIcon(item: RecentItem) {
    if (item.kind === "project") return "ph:folder-simple";
    if (item.kind === "file") {
      if (isPdfPath(item.name)) return "ph:file-pdf";
      return isMarkdownPath(item.name) ? "ph:file-md" : "ph:file";
    }
    if (item.language === "drawing") return "mdi:draw";
    return item.language === "latex" ? "ph:function" : "ph:file-text";
  }

  function needsDownload(item: RecentItem) {
    return item.kind !== "file" && item.language !== "drawing" && linkedPath(item) === null;
  }
</script>

<div class="scroll-thin h-full overflow-y-auto bg-[var(--color-surface-muted)] px-6 py-6 lg:px-10">
  <h1 class="mb-6 text-2xl font-bold text-[var(--color-ink)]">Recents</h1>

  {#if loading}
    <div class="flex min-h-[45vh] items-center justify-center text-[var(--color-ink-muted)]">
      <Icon icon="ph:circle-notch" class="animate-spin text-2xl" />
    </div>
  {:else if shownItems.length === 0}
    <EmptyState icon="ph:clock-counter-clockwise" heading="Nothing opened yet" message="Cloud documents, projects, drawings and files you open here or in the browser will appear here." />
  {:else}
    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
      {#each shownItems as item (`${item.kind}:${item.id}`)}
        <button class="card card-interactive flex items-center gap-3 px-3 py-2 text-left" onclick={() => openRecent(item, oncloneproject)}>
          <Icon icon={itemIcon(item)} class="shrink-0 text-xl {item.language === 'drawing' ? 'text-orange-500' : 'text-[var(--color-accent)]'}" />
          <span class="min-w-0 flex-1 truncate text-sm font-medium">{item.name}</span>
          {#if needsDownload(item)}
            <Icon icon="mdi:cloud-download" class="shrink-0 text-sm text-[var(--color-ink-muted)]" />
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>
