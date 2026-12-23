<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "@iconify/svelte";
  import { folderColorOptions } from "#lib/ts/folder-colors";
  import { iconLabel, matchingIconGroups } from "#lib/ts/team-icon-groups";

  let { icon = $bindable(), color = $bindable(), children }: { icon: string; color: string; children: Snippet } = $props();

  let open = $state(false);
  let query = $state("");
  const groups = $derived(matchingIconGroups(query));
</script>

<div class="flex flex-col gap-3">
  <div class="flex items-center gap-4">
    <button
      type="button"
      class="flex h-14 w-14 shrink-0 items-center justify-center rounded-xl bg-[var(--color-accent-soft)] text-[var(--color-accent)] transition hover:ring-2 hover:ring-[var(--color-accent)]"
      style={color ? `color: ${color}; background-color: ${color}26;` : ""}
      title="Change icon and color"
      aria-label="Change icon and color"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      <Icon {icon} class="text-3xl" />
    </button>
    <div class="min-w-0 flex-1">{@render children()}</div>
  </div>

  {#if open}
    <div class="flex flex-col gap-3 rounded-lg border border-[var(--color-line)] p-3">
      <div class="flex flex-wrap gap-2" role="group" aria-label="Team color">
        {#each folderColorOptions as option (option.label)}
          {const value = $derived(option.value ?? "")}
          <button
            type="button"
            class="h-6 w-6 rounded-full {color === value ? 'ring-2 ring-[var(--color-ink)] ring-offset-2 ring-offset-[var(--color-surface-raised)]' : ''}"
            style="background-color: {option.value ?? 'var(--color-accent)'};"
            title={option.label}
            aria-label="{option.label} team color"
            aria-pressed={color === value}
            onclick={() => (color = value)}
          ></button>
        {/each}
      </div>
      <input type="search" class="field w-full px-3 py-1.5 text-xs" bind:value={query} placeholder="Search icons" aria-label="Search icons" />
      <div class="scroll-thin max-h-44 overflow-y-auto">
        {#each groups as group (group.label)}
          <p class="section-label pb-1 pt-2">{group.label}</p>
          <div class="flex flex-wrap gap-1">
            {#each group.icons as option (option)}
              <button
                type="button"
                class="flex h-8 w-8 items-center justify-center rounded-md {icon === option
                  ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
                  : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}"
                title={iconLabel(option)}
                aria-label={iconLabel(option)}
                aria-pressed={icon === option}
                onclick={() => (icon = option)}
              >
                <Icon icon={option} class="text-lg" />
              </button>
            {/each}
          </div>
        {:else}
          <p class="py-3 text-center text-xs text-[var(--color-ink-muted)]">No icon matches your search.</p>
        {/each}
      </div>
    </div>
  {/if}
</div>
