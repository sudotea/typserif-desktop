<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import {
    addPackageTeam,
    addPackageUser,
    fetchPackageAccess,
    removePackageTeam,
    removePackageUser,
    setPackageVisibility,
    type PackageAccess,
    type PackageVisibility,
  } from "#lib/ts/package-access";
  import type { ServerPackage } from "#lib/ts/server-packages";
  import { app } from "#lib/ts/state.svelte";
  import Modal from "../Modal.svelte";
  import PersonRow from "../sharing/PersonRow.svelte";

  interface Props {
    pack: ServerPackage;
    onchanged: (visibility: PackageVisibility) => void;
    onclose: () => void;
  }

  let { pack, onchanged, onclose }: Props = $props();

  const visibilityOptions: { value: PackageVisibility; label: string; icon: string; description: string }[] = [
    { value: "public", label: "Public", icon: "ph:globe", description: "Everyone on this server can find and import it." },
    { value: "private", label: "Private", icon: "ph:lock-key", description: "Only the owner and the people and teams below." },
  ];

  let access = $state<PackageAccess | null>(null);
  let email = $state("");
  let teamId = $state("");
  let busy = $state(false);
  let problem = $state("");

  const otherTeams = $derived(
    app.cloudSpaces.filter((space) => space.id !== pack.owner_id && !access?.teams.some((team) => team.id === space.id)),
  );

  async function run(action: () => Promise<PackageAccess>): Promise<boolean> {
    if (busy) return false;
    busy = true;
    problem = "";
    try {
      access = await action();
      onchanged(access.visibility);
      return true;
    } catch (error) {
      problem = api.errorMessage(error);
      return false;
    } finally {
      busy = false;
    }
  }

  async function addPerson(event: SubmitEvent) {
    event.preventDefault();
    if (await run(() => addPackageUser(pack.id, email.trim()))) email = "";
  }

  async function addTeam(event: SubmitEvent) {
    event.preventDefault();
    if (teamId && (await run(() => addPackageTeam(pack.id, teamId)))) teamId = "";
  }

  onMount(() => {
    run(() => fetchPackageAccess(pack.id));
  });
</script>

<Modal title={`Who can use ${pack.name}`} icon="ph:lock-key" width="max-w-lg" {onclose}>
  <div class="flex flex-col gap-5">
    {#if problem}<p class="text-xs text-[var(--color-danger)]">{problem}</p>{/if}
    {#if access}
      <div class="grid grid-cols-2 gap-2">
        {#each visibilityOptions as option (option.value)}
          {const selected = $derived(access.visibility === option.value)}
          <button
            class="rounded-md border p-3 text-left text-xs transition-colors {selected
              ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)]'
              : 'border-[var(--color-line)] hover:bg-[var(--color-surface-sunken)]'}"
            aria-pressed={selected}
            disabled={busy || selected}
            onclick={() => run(() => setPackageVisibility(pack.id, option.value))}
          >
            <span class="flex items-center gap-2 font-medium"><Icon icon={option.icon} />{option.label}</span>
            <span class="mt-1 block text-[var(--color-ink-muted)]">{option.description}</span>
          </button>
        {/each}
      </div>

      {#if access.visibility === "private"}
        <section>
          <h3 class="section-label pb-1">People</h3>
          <form class="flex gap-2 pb-1" onsubmit={addPerson}>
            <input type="email" required bind:value={email} placeholder="Email address" aria-label="Email address" class="field field-sm h-8 min-w-0 flex-1" />
            <button class="btn btn-primary" disabled={busy}>Add</button>
          </form>
          {#each access.users as person (person.id)}
            <PersonRow name={person.username} email={person.email}>
              <button class="icon-btn" disabled={busy} title="Remove" aria-label="Remove {person.username}" onclick={() => run(() => removePackageUser(pack.id, person.id))}>
                <Icon icon="ph:x" class="text-xs" />
              </button>
            </PersonRow>
          {/each}
        </section>

        <section>
          <h3 class="section-label pb-1">Teams</h3>
          {#if otherTeams.length > 0}
            <form class="flex gap-2 pb-1" onsubmit={addTeam}>
              <select bind:value={teamId} aria-label="Team" class="field field-sm h-8 min-w-0 flex-1">
                <option value="">Choose a team</option>
                {#each otherTeams as team (team.id)}<option value={team.id}>{team.name}</option>{/each}
              </select>
              <button class="btn btn-primary" disabled={busy || !teamId}>Add</button>
            </form>
          {/if}
          {#each access.teams as team (team.id)}
            <PersonRow name={team.name} email={null}>
              <button class="icon-btn" disabled={busy} title="Remove" aria-label="Remove {team.name}" onclick={() => run(() => removePackageTeam(pack.id, team.id))}>
                <Icon icon="ph:x" class="text-xs" />
              </button>
            </PersonRow>
          {:else}
            <p class="text-xs text-[var(--color-ink-muted)]">No teams added. Every member of an added team can import the package.</p>
          {/each}
        </section>
      {/if}
    {:else if !problem}
      <p class="text-xs text-[var(--color-ink-muted)]">Loading...</p>
    {/if}
  </div>

  {#snippet footer()}
    <button class="btn btn-primary" onclick={onclose}>Done</button>
  {/snippet}
</Modal>
