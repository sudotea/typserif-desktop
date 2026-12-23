<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import Modal from "#lib/components/Modal.svelte";
  import { focusOnMount } from "#lib/ts/focus-on-mount";
  import type { ImageSource, PickableImage } from "#lib/ts/editor/image-sources";
  import * as api from "#lib/ts/api";

  let { source, onInsert, onClose }: {
    source: ImageSource;
    onInsert: (code: string) => void;
    onClose: () => void;
  } = $props();

  const MAX_SHOWN = 120;

  let images = $state.raw<PickableImage[]>([]);
  let previews = $state<Record<string, string>>({});
  let loading = $state(true);
  let inserting = $state(false);
  let problem = $state("");
  let searchQuery = $state("");
  let width = $state("100%");
  let caption = $state("");
  const requested = new Set<string>();

  let matchingImages = $derived(
    images.filter((image) => image.location.toLowerCase().includes(searchQuery.trim().toLowerCase())),
  );
  let visibleImages = $derived(matchingImages.slice(0, MAX_SHOWN));

  async function insert(chooseReferences: () => Promise<string[]>) {
    if (inserting) return;
    inserting = true;
    problem = "";
    try {
      const references = await chooseReferences();
      if (references.length > 0) onInsert(references.map((reference) => source.build(reference, width.trim(), caption.trim())).join("\n\n"));
    } catch (error) {
      problem = api.errorMessage(error);
    }
    inserting = false;
  }

  async function loadPreviews(shown: PickableImage[], isCurrent: () => boolean) {
    for (const { path } of shown) {
      if (!isCurrent()) return;
      if (requested.has(path)) continue;
      requested.add(path);
      const result = await api.thumbnail(path).catch(() => null);
      if (result?.kind === "image") previews[path] = result.data;
    }
  }

  $effect(() => {
    let current = true;
    void loadPreviews(visibleImages, () => current);
    return () => (current = false);
  });

  onMount(async () => {
    try {
      images = await source.load();
    } catch (error) {
      problem = api.errorMessage(error);
    }
    loading = false;
  });
</script>

<Modal title="Insert image" icon="ph:image" width="max-w-2xl" onclose={onClose}>
  <div class="flex flex-col gap-3">
    <div class="flex gap-2">
      <div class="relative flex-1">
        <Icon icon="ph:magnifying-glass" class="absolute left-3 top-1/2 -translate-y-1/2 text-lg text-[var(--color-ink-muted)]" />
        <input
          type="search"
          bind:value={searchQuery}
          placeholder={source.isMarkdown ? "Search images in your workspace" : "Search images in this project and your shared assets"}
          use:focusOnMount
          class="field pl-9"
        />
      </div>
      {#if !source.isMarkdown}
        <label class="flex items-center gap-2 text-xs text-[var(--color-ink-muted)]">
          Width
          <input
            bind:value={width}
            placeholder="auto"
            class="field w-20 px-2"
          />
        </label>
      {/if}
      {#if source.addFromDevice}
        <button type="button" class="btn btn-secondary shrink-0" disabled={inserting} onclick={() => source.addFromDevice && insert(source.addFromDevice)}>
          <Icon icon="ph:upload-simple" />
          From this device
        </button>
      {/if}
    </div>
    <input bind:value={caption} placeholder={source.isMarkdown ? "Description (optional)" : "Caption (optional)"} aria-label={source.isMarkdown ? "Description" : "Caption"} class="field" />

    {#if problem}
      <p role="alert" class="text-sm text-[var(--color-danger)]">{problem}</p>
    {/if}

    {#if loading}
      <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="ph:circle-notch" class="animate-spin" /> Loading images...</p>
    {:else if visibleImages.length === 0}
      <p class="py-6 text-center text-sm text-[var(--color-ink-muted)]">
        {images.length === 0 ? source.isMarkdown ? "No images in your workspace yet." : "No images yet. Add some from Images and fonts." : "No images match your search."}
      </p>
    {:else}
      <div class="scroll-thin grid max-h-96 grid-cols-2 gap-3 overflow-y-auto sm:grid-cols-4">
        {#each visibleImages as image (image.path)}
          <button
            type="button"
            disabled={inserting}
            onclick={() => insert(async () => [await image.choose()])}
            class="flex flex-col overflow-hidden rounded-md border border-[var(--color-line)] text-left transition hover:border-[var(--color-accent)]"
          >
            <div class="flex aspect-square items-center justify-center bg-[var(--color-surface-muted)]">
              {#if previews[image.path]}
                <img src={previews[image.path]} alt={image.name} class="max-h-full max-w-full object-contain" />
              {:else}
                <Icon icon="ph:image" class="text-3xl text-[var(--color-ink-muted)]" />
              {/if}
            </div>
            <div class="px-2 py-1.5">
              <p class="truncate text-xs font-medium" title={image.location}>{image.name}</p>
              <p class="text-[10px] text-[var(--color-ink-muted)]">{image.section}</p>
            </div>
          </button>
        {/each}
      </div>
      {#if matchingImages.length > MAX_SHOWN}
        <p class="text-xs text-[var(--color-ink-muted)]">Showing {MAX_SHOWN} of {matchingImages.length} images. Search to find others.</p>
      {/if}
    {/if}
  </div>
</Modal>
