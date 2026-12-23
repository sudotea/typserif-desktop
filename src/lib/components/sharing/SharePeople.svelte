<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import PersonRow from "./PersonRow.svelte";
  import { requestTransfer } from "#lib/ts/ownership";
  import {
    fetchCollaborators,
    inviteCollaborator,
    removeCollaborator,
    shareRoles,
    type Collaborator,
    type ItemOwner,
    type ShareItem,
  } from "#lib/ts/sharing";

  interface Props {
    item: ShareItem;
    canManage: boolean;
    canTransfer: boolean;
    owner: ItemOwner | null;
    ontransfer: () => void;
  }

  let { item, canManage, canTransfer, owner, ontransfer }: Props = $props();

  let people = $state<Collaborator[]>([]);
  let email = $state("");
  let role = $state("editor");
  let busy = $state(false);
  let problem = $state("");
  let newOwner = $state<Collaborator | null>(null);

  async function run(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    problem = "";
    try {
      await action();
    } catch (error) {
      problem = api.errorMessage(error);
    }
    people = await fetchCollaborators(item).catch(() => people);
    busy = false;
  }

  async function invite(event: SubmitEvent) {
    event.preventDefault();
    await run(async () => {
      await inviteCollaborator(item, email, role);
      email = "";
    });
  }

  async function offerOwnership(person: Collaborator) {
    newOwner = null;
    await run(async () => {
      await requestTransfer(item, person.user_id);
      ontransfer();
    });
  }

  async function changeRole(person: Collaborator, select: HTMLSelectElement) {
    const newRole = select.value;
    await run(() => inviteCollaborator(item, person.email, newRole));
    select.value = people.find((other) => other.id === person.id)?.role ?? person.role;
  }

  onMount(async () => {
    try {
      people = await fetchCollaborators(item);
    } catch (error) {
      problem = api.errorMessage(error);
    }
  });
</script>

{#if canManage}
  <form class="flex items-center gap-2" onsubmit={invite}>
    <input type="email" required bind:value={email} placeholder="Email address" aria-label="Email address" class="field field-sm h-8 min-w-0 flex-1" />
    <select bind:value={role} aria-label="Role" class="field field-sm h-8 w-auto">
      {#each shareRoles as option (option.value)}<option value={option.value}>{option.label}</option>{/each}
    </select>
    <button class="btn btn-primary" disabled={busy}>Invite</button>
  </form>
{/if}

{#if problem}
  <p class="text-xs text-[var(--color-danger)]">{problem}</p>
{/if}

{#if people.length > 0 || owner}
  <section>
    <h3 class="section-label pb-1">People with access</h3>
    {#if owner}
      <PersonRow name={owner.username} email={owner.email}>
        <span class="text-xs text-[var(--color-ink-muted)]">Owner</span>
      </PersonRow>
    {/if}
    {#each people as person (person.id)}
      <PersonRow name={person.username} email={person.email}>
        {#if canManage}
          <select
            value={person.role}
            disabled={busy}
            aria-label="Role of {person.username}"
            class="field field-sm w-auto"
            onchange={(event) => changeRole(person, event.currentTarget)}
          >
            {#each shareRoles as option (option.value)}<option value={option.value}>{option.label}</option>{/each}
          </select>
          {#if canTransfer}
            <button class="icon-btn" disabled={busy} title="Make owner" aria-label="Make {person.username} the owner" onclick={() => (newOwner = person)}>
              <Icon icon="ph:crown" class="text-xs" />
            </button>
          {/if}
          <button
            class="icon-btn"
            disabled={busy}
            title="Remove access"
            aria-label="Remove {person.username}"
            onclick={() => run(() => removeCollaborator(item, person.id))}
          >
            <Icon icon="ph:x" class="text-xs" />
          </button>
        {:else}
          <span class="text-xs capitalize text-[var(--color-ink-muted)]">{person.role}</span>
        {/if}
      </PersonRow>
      {#if newOwner?.id === person.id}
        <div class="my-1 flex items-center gap-2 rounded-md bg-[var(--color-warning)]/10 px-3 py-2 text-xs">
          <span class="flex-1">Ask {person.username} to become the owner? You stay on as an editor once they accept.</span>
          <button class="btn btn-ghost h-6 px-2" onclick={() => (newOwner = null)}>Cancel</button>
          <button class="btn btn-primary h-6 px-2" onclick={() => offerOwnership(person)}>Ask</button>
        </div>
      {/if}
    {/each}
  </section>
{/if}
