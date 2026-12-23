<script lang="ts">
  import Icon from "@iconify/svelte";
  import { openCloudSpace } from "#lib/ts/cloud-spaces";
  import { dialogs, type Dialog } from "#lib/ts/page/dialogs.svelte";
  import { app, confirmServerHas, setError } from "#lib/ts/state.svelte";
  import { teamColor, teamIcon } from "#lib/ts/team-icons";
  import SidebarItem from "./SidebarItem.svelte";

  let { collapsed }: { collapsed: boolean } = $props();

  async function openTeamDialog(dialog: Dialog) {
    if (await confirmServerHas("teams")) dialogs.current = dialog;
    else setError("Could not confirm that your Typserif server supports team settings in the app. Check the connection or update the server.");
  }
</script>

<div class="space-y-px">
  {#if collapsed}
    {#if app.cloudSpaces.length > 0}<div class="mx-1.5 mb-1.5 h-px bg-[var(--color-line)]"></div>{/if}
  {:else}
    <div class="flex items-center justify-between px-2 pb-1">
      <p class="text-[10px] font-semibold uppercase tracking-wider text-[var(--color-ink-subtle)]">Teams</p>
      <button
        class="rounded p-0.5 text-[var(--color-ink-subtle)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]"
        title="New team"
        aria-label="New team"
        onclick={() => openTeamDialog({ kind: "new-team" })}
      >
        <Icon icon="ph:plus" class="text-xs" />
      </button>
    </div>
  {/if}

  {#each app.cloudSpaces as space (space.id)}
    <div class="group relative">
      <SidebarItem
        label={space.name}
        icon={teamIcon(space)}
        color={teamColor(space)}
        {collapsed}
        title={space.description || space.name}
        active={app.scope === "cloud" && app.cloudSpace === space.id}
        onclick={() => openCloudSpace(space.id)}
      />
      {#if !collapsed}
        <button
          class="absolute right-1 top-1/2 -translate-y-1/2 rounded bg-[var(--color-surface-sunken)] p-1 text-[var(--color-ink-muted)] opacity-0 hover:text-[var(--color-ink)] focus-visible:opacity-100 group-hover:opacity-100"
          title="Team settings"
          aria-label="{space.name} settings"
          onclick={() => openTeamDialog({ kind: "team-settings", teamId: space.id })}
        >
          <Icon icon="ph:gear" class="text-sm" />
        </button>
      {/if}
    </div>
  {/each}

  {#if !collapsed && app.cloudSpaces.length === 0}
    <SidebarItem label="New team" icon="ph:users-four" {collapsed} onclick={() => openTeamDialog({ kind: "new-team" })} />
  {/if}
</div>
