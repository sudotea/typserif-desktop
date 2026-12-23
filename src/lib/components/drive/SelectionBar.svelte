<script lang="ts">
  import Icon from "@iconify/svelte";

  interface Props {
    count: number;
    canChange?: boolean;
    canStar: boolean;
    starred: boolean;
    busy: boolean;
    onmove: () => void;
    onstar: () => void;
    ondelete: () => void;
    onclear: () => void;
  }

  let { count, canChange = true, canStar, starred, busy, onmove, onstar, ondelete, onclear }: Props = $props();
</script>

<div
  data-keep-selection
  class="fixed bottom-6 left-1/2 z-40 flex -translate-x-1/2 items-center gap-1 rounded-xl border border-[var(--color-line)] bg-[var(--color-surface-raised)] px-2 py-1.5 shadow-2xl"
  role="toolbar"
  aria-label="Selected items"
>
  <button class="icon-btn" title="Clear selection" aria-label="Clear selection" onclick={onclear}>
    <Icon icon="mdi:close" class="text-lg" />
  </button>
  <span class="px-2 text-sm font-medium tabular-nums">{count} selected</span>
  <div class="divider-v"></div>
  {#if canChange}
    <button class="btn btn-ghost" disabled={busy} onclick={onmove}>
      <Icon icon="mdi:folder-move-outline" class="text-lg" /> Move
    </button>
  {/if}
  {#if canStar}
    <button class="btn btn-ghost" disabled={busy} onclick={onstar}>
      <Icon icon={starred ? "mdi:star-off-outline" : "mdi:star-outline"} class="text-lg" />
      {starred ? "Unstar" : "Star"}
    </button>
  {/if}
  {#if canChange}
    <button class="btn btn-ghost text-[var(--color-danger)]" disabled={busy} onclick={ondelete}>
      <Icon icon={busy ? "mdi:loading" : "mdi:trash-can-outline"} class="text-lg {busy ? 'animate-spin' : ''}" /> Delete
    </button>
  {/if}
</div>
