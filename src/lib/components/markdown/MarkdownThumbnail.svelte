<script lang="ts">
  import { renderMarkdown } from "#lib/ts/editor/markdown-preview";
  import MarkdownArticle from "./MarkdownArticle.svelte";

  let { content }: { content: string } = $props();

  const html = $derived(renderMarkdown(content, () => null));
</script>

<div inert class="thumbnail absolute inset-0 overflow-hidden bg-[var(--color-surface)] px-3.5 py-3 text-[10px] text-[var(--color-ink)]">
  <MarkdownArticle {html} />
</div>

<style>
  .thumbnail :global(img) {
    display: none;
  }
</style>
