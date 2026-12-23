<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { fetchOwnTemplates, ownTemplateKey, type OwnTemplate } from "#lib/ts/drawing/own-templates";
  import { builtInTemplates } from "#lib/ts/drawing/templates";

  let { template = $bindable() }: { template: string } = $props();

  let ownTemplates = $state<OwnTemplate[]>([]);

  onMount(async () => {
    template = "blank";
    ownTemplates = await fetchOwnTemplates();
  });
</script>

{#snippet choice(id: string, name: string, description: string, icon: string)}
  <button
    type="button"
    role="radio"
    aria-checked={template === id}
    onclick={() => (template = id)}
    class="flex items-start gap-2 rounded-md border px-3 py-2 text-left transition-colors
      {template === id
        ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-ink)]'
        : 'border-[var(--color-line)] text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}"
  >
    <Icon {icon} class="mt-0.5 shrink-0 text-base text-orange-500" />
    <span class="min-w-0">
      <span class="block truncate font-medium text-[var(--color-ink)]">{name}</span>
      <span class="block">{description}</span>
    </span>
  </button>
{/snippet}

<div class="flex flex-col gap-1.5 text-xs" role="radiogroup" aria-label="Template">
  <span class="font-medium text-[var(--color-ink-muted)]">Start from</span>
  <div class="grid grid-cols-2 gap-2">
    {#each builtInTemplates as option (option.id)}
      {@render choice(option.id, option.name, option.description, option.icon)}
    {/each}
  </div>
  {#if ownTemplates.length > 0}
    <span class="pt-2 font-medium text-[var(--color-ink-muted)]">Your templates</span>
    <div class="grid grid-cols-2 gap-2">
      {#each ownTemplates as option (option.id)}
        {@render choice(ownTemplateKey(option.id), option.title, "A copy of this drawing", "mdi:draw")}
      {/each}
    </div>
  {/if}
</div>
