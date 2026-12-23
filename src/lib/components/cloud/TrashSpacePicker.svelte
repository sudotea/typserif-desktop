<script lang="ts">
  import Icon from "@iconify/svelte";
  import { showSpace } from "#lib/ts/cloud-spaces";
  import { app } from "#lib/ts/state.svelte";
  import { teamColor, teamIcon } from "#lib/ts/team-icons";

  let { disabled }: { disabled: boolean } = $props();
</script>

{#snippet option(label: string, icon: string, color: string | null, teamId: string | null)}
  {const active = $derived(app.cloudSpace === teamId)}
  <button
    class="flex items-center gap-1.5 border px-2.5 py-1 text-xs font-medium transition-colors disabled:opacity-50 {active
      ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
      : 'border-[var(--color-line)] bg-[var(--color-surface)] text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
    title={label}
    aria-pressed={active}
    {disabled}
    onclick={() => showSpace(teamId)}
  >
    <Icon {icon} class="shrink-0 text-sm" style={color ? `color: ${color}` : ""} />
    <span class="max-w-40 truncate">{label}</span>
  </button>
{/snippet}

{#if app.cloudSpaces.length > 0}
  <div class="mb-4 flex flex-wrap gap-1.5" role="group" aria-label="Whose trash to show">
    {@render option("Home", "mdi:cloud", null, null)}
    {#each app.cloudSpaces as space (space.id)}
      {@render option(space.name, teamIcon(space), teamColor(space), space.id)}
    {/each}
  </div>
{/if}
