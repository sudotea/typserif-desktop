<script lang="ts">
  interface TagLabel {
    id: string;
    name: string;
    color: string;
  }

  let { tags, limit }: { tags: TagLabel[]; limit: number } = $props();

  const shown = $derived(tags.slice(0, limit));
  const hiddenCount = $derived(tags.length - shown.length);
  const allNames = $derived(tags.map((tag) => tag.name).join(", "));
</script>

{#if tags.length > 0}
  <span class="pointer-events-auto flex min-w-0 flex-wrap items-center gap-1 text-[11px] font-medium leading-none text-[var(--color-ink-muted)]" title={allNames}>
    {#each shown as tag (tag.id)}
      <span class="flex h-5 min-w-0 items-center gap-1.5 bg-[var(--color-surface-sunken)] px-1.5">
        <span class="h-2 w-2 shrink-0" style="background-color: {tag.color}"></span>
        <span class="max-w-32 truncate leading-5">{tag.name}</span>
      </span>
    {/each}
    {#if hiddenCount > 0}
      <span class="flex h-5 shrink-0 items-center bg-[var(--color-surface-sunken)] px-1.5">+{hiddenCount}</span>
    {/if}
  </span>
{/if}
