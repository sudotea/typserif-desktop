<script lang="ts">
  import { imageLinks, renderMarkdown } from "#lib/ts/editor/markdown-preview";
  import type { CardImageLoader } from "#lib/ts/markdown-card-images";
  import MarkdownArticle from "./MarkdownArticle.svelte";

  let { content, loadImage }: { content: string; loadImage?: CardImageLoader } = $props();

  const SHOWN_IMAGES = 3;

  let images = $state.raw<Record<string, string>>({});
  const html = $derived(renderMarkdown(content, (href) => images[href] ?? null));

  $effect(() => {
    const load = loadImage;
    if (!load) return;
    let cancelled = false;
    for (const href of imageLinks(content).slice(0, SHOWN_IMAGES)) {
      load(href)
        .then((source) => {
          if (source && !cancelled) images = { ...images, [href]: source };
        })
        .catch(() => {});
    }
    return () => {
      cancelled = true;
    };
  });
</script>

<div inert class="thumbnail absolute inset-0 overflow-hidden bg-[var(--color-surface)] px-3.5 py-3 text-[10px] text-[var(--color-ink)]">
  <MarkdownArticle {html} />
</div>

<style>
  .thumbnail :global(img:not([src])) {
    display: none;
  }
</style>
