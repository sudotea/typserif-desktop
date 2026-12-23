<script lang="ts">
  import Icon from "@iconify/svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import { formatKeys, type HotkeyItem } from "#lib/ts/settings/hotkey-labels";

  interface Props {
    title: string;
    items: HotkeyItem[];
    editingId?: string | null;
    onedit?: (id: string) => void;
    onreset?: (id: string) => void;
  }

  let { title, items, editingId = null, onedit, onreset }: Props = $props();
</script>

<SettingsCard {title}>
  {#each items as item}
    <div class="flex items-center justify-between gap-4 px-4 py-2">
      <span class="text-xs">{item.label}</span>
      {#if onedit && editingId === item.id}
        <span class="text-xs text-[var(--color-accent)]">Press keys… (Esc to cancel)</span>
      {:else}
        <span class="flex shrink-0 items-center gap-1">
          {#each typeof item.keys === "string" ? formatKeys(item.keys) : item.keys as key}
            <kbd class="rounded-md border border-b-2 border-[var(--color-line)] bg-[var(--color-surface-muted)] px-1.5 py-0.5 font-sans text-[10px] font-medium text-[var(--color-ink-muted)]">
              {key}
            </kbd>
          {/each}
          {#if onreset && item.customized}
            <button
              class="icon-btn icon-btn-sm"
              title="Reset to default"
              aria-label="Reset to default"
              onclick={() => onreset(item.id!)}
            >
              <Icon icon="ph:arrow-counter-clockwise" class="text-xs" />
            </button>
          {/if}
          {#if onedit}
            <button
              class="icon-btn icon-btn-sm"
              title="Change shortcut"
              aria-label="Change shortcut"
              onclick={() => onedit(item.id!)}
            >
              <Icon icon="ph:pencil-simple" class="text-xs" />
            </button>
          {/if}
        </span>
      {/if}
    </div>
  {/each}
</SettingsCard>
