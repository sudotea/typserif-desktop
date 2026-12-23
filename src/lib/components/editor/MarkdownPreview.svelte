<script lang="ts">
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import MarkdownArticle from "#lib/components/markdown/MarkdownArticle.svelte";
  import * as api from "#lib/ts/api";
  import { renderMarkdown, resolveRelativePath } from "#lib/ts/editor/markdown-preview";

  let {
    content,
    filePath,
    workspacePath,
    onopenfile,
  }: {
    content: string;
    filePath: string;
    workspacePath: string;
    onopenfile: (path: string) => void;
  } = $props();

  const OPENABLE_LINK = /^(?:https?|mailto):/i;

  let images = $state.raw<Record<string, string>>({});
  const requested = new Set<string>();

  function imageSource(href: string): string | null {
    const fullPath = resolveRelativePath(workspacePath, href);
    if (fullPath === null || !api.isImagePath(fullPath)) return null;
    if (!requested.has(fullPath)) {
      requested.add(fullPath);
      api
        .readImage(fullPath)
        .then((image) => (images = { ...images, [fullPath]: image.data }))
        .catch(() => {});
    }
    return images[fullPath] ?? null;
  }

  const html = $derived(renderMarkdown(content, imageSource));

  function followLink(event: MouseEvent) {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (OPENABLE_LINK.test(href)) {
      openUrl(href).catch(() => {});
      return;
    }
    const path = resolveRelativePath(filePath, href);
    if (path) onopenfile(path);
  }
</script>

<div class="flex h-full flex-col bg-[var(--color-canvas)]">
  <div class="bar gap-2 pl-3 pr-1.5 text-xs">
    <Icon icon="ph:eye" class="text-sm text-[var(--color-ink-subtle)]" />
    <span class="text-[var(--color-ink-muted)]">Markdown preview</span>
  </div>
  <div class="scroll-thin min-h-0 flex-1 overflow-auto bg-[var(--color-surface)]">
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div
      class="min-h-full px-8 py-6"
      onclick={followLink}
      onauxclick={followLink}
    >
      <MarkdownArticle {html} />
    </div>
  </div>
</div>
