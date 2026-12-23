<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import { fromAction } from "svelte/attachments";
  import AppNotices from "#lib/components/page/AppNotices.svelte";
  import WindowControls from "#lib/components/WindowControls.svelte";
  import { focusTrap } from "#lib/ts/focus-trap";
  import { isMac } from "#lib/ts/platform";

  interface Props {
    title: string;
    onclose: () => void;
    children: Snippet;
  }

  let { title, onclose, children }: Props = $props();

  const nativeTitleBar = isMac();

  function handleKey(event: KeyboardEvent) {
    const dialogOnTop = document.querySelectorAll('[role="dialog"]').length > 1;
    if (event.key === "Escape" && !dialogOnTop) onclose();
  }
</script>

<svelte:window onkeydown={handleKey} />

<div
  class="fixed inset-0 z-50 flex flex-col bg-[var(--color-surface-muted)] text-[var(--color-ink)] outline-none"
  {@attach fromAction(focusTrap)}
  tabindex="-1"
  role="dialog"
  aria-modal="true"
  aria-label={title}
>
  <header
    data-tauri-drag-region
    class="flex h-14 shrink-0 select-none items-center gap-1.5 border-b border-[var(--color-line)] bg-[var(--color-surface)] {nativeTitleBar ? 'pl-20 pr-3' : 'pl-4'}"
  >
    <button class="btn btn-ghost px-2" onclick={onclose}>
      <Icon icon="ph:arrow-left" />
      Back
    </button>
    <div class="divider-v"></div>
    <h1 data-tauri-drag-region class="px-1 text-sm font-semibold">{title}</h1>
    <div data-tauri-drag-region class="h-full flex-1"></div>
    {#if !nativeTitleBar}
      <WindowControls />
    {/if}
  </header>
  <AppNotices />
  <div class="flex min-h-0 flex-1">
    {@render children()}
  </div>
</div>
