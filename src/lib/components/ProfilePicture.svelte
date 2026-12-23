<script lang="ts">
  let { source, name, sizeClass = "h-7 w-7 text-xs" }: { source: string | null; name: string; sizeClass?: string } = $props();

  const initial = $derived(name.charAt(0).toUpperCase() || "?");
</script>

<span
  class="flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-[var(--color-accent-soft)] font-bold text-[var(--color-accent)] {sizeClass}"
>
  {#if source}
    <img src={source} alt={name} class="h-full w-full object-cover" />
  {:else}
    {initial}
  {/if}
</span>
