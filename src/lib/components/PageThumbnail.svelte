<script lang="ts">
  import Icon from "@iconify/svelte";
  import MarkdownThumbnail from "./markdown/MarkdownThumbnail.svelte";
  import type { CardImageLoader } from "#lib/ts/markdown-card-images";
  import { pagePicture } from "#lib/ts/thumbnail-image";

  interface Props {
    thumbnail: { kind: string; data: string } | null;
    name: string;
    fallbackIcon: string;
    fallbackClass?: string;
    loadImage?: CardImageLoader;
  }

  let {
    thumbnail,
    name,
    fallbackIcon,
    fallbackClass = "bg-[var(--color-accent-soft)] text-[var(--color-accent)]",
    loadImage,
  }: Props = $props();

  let pageSource = $state<string | null>(null);

  $effect(() => {
    const svg = thumbnail?.kind === "svg" ? thumbnail.data : null;
    pageSource = null;
    if (!svg) return;
    let cancelled = false;
    pagePicture(svg).then((url) => {
      if (!cancelled) pageSource = url;
    });
    return () => {
      cancelled = true;
    };
  });

  const markdown = $derived(thumbnail?.kind === "markdown" ? thumbnail.data : "");
  const source = $derived(thumbnail?.kind === "svg" ? pageSource : thumbnail?.kind === "image" ? thumbnail.data : null);
</script>

<div
  class="pointer-events-none relative flex min-h-40 w-full flex-grow items-center justify-center overflow-hidden border-b border-[var(--color-line)] bg-[var(--color-surface-muted)]"
>
  {#if markdown.trim()}
    <MarkdownThumbnail content={markdown} {loadImage} />
  {:else if thumbnail?.kind === "svg" && source}
    <div class="absolute inset-0 flex items-start justify-center bg-white">
      <img src={source} alt={name} class="h-auto w-full" draggable="false" decoding="async" />
    </div>
  {:else if source}
    <img
      src={source}
      alt={name}
      class="absolute inset-0 h-full w-full object-cover"
      draggable="false" decoding="async"
    />
  {:else}
    <div class="rounded-xl p-3.5 {fallbackClass}">
      <Icon icon={fallbackIcon} class="text-3xl" />
    </div>
  {/if}
</div>
