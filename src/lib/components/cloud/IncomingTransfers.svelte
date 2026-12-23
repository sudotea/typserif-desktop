<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/ts/api";
  import { acceptTransfer, cancelTransfer, fetchIncomingTransfers, type OwnershipTransfer } from "#lib/ts/ownership";
  import { refreshCloud } from "#lib/ts/state.svelte";

  let transfers = $state<OwnershipTransfer[]>([]);
  let busyId = $state<string | null>(null);
  let problem = $state("");

  async function respond(transfer: OwnershipTransfer, accept: boolean) {
    busyId = transfer.id;
    problem = "";
    try {
      if (accept) await acceptTransfer(transfer.id);
      else await cancelTransfer(transfer.id);
      transfers = transfers.filter((other) => other.id !== transfer.id);
      if (accept) await refreshCloud();
    } catch (error) {
      problem = api.errorMessage(error);
    }
    busyId = null;
  }

  onMount(async () => {
    transfers = await fetchIncomingTransfers();
  });
</script>

{#if transfers.length > 0}
  <section class="mb-4 flex flex-col gap-2" aria-label="Ownership requests">
    {#each transfers as transfer (transfer.id)}
      <div class="card flex flex-wrap items-center gap-3 px-4 py-3">
        <div class="min-w-0 flex-1 text-xs">
          <p><b>{transfer.from_username}</b> wants to make you the owner of the {transfer.item_kind} <b>{transfer.item_name}</b>.</p>
          <p class="text-[var(--color-ink-muted)]">Accepting moves it into your drive and counts it toward your storage. {transfer.from_username} stays on as an editor.</p>
        </div>
        <button class="btn btn-secondary" disabled={busyId !== null} onclick={() => respond(transfer, false)}>Decline</button>
        <button class="btn btn-primary" disabled={busyId !== null} onclick={() => respond(transfer, true)}>Accept</button>
      </div>
    {/each}
    {#if problem}<p class="text-xs text-[var(--color-danger)]">{problem}</p>{/if}
  </section>
{/if}
