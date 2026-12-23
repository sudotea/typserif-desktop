<script lang="ts">
  import { errorMessage } from "#lib/ts/api";
  import { app } from "#lib/ts/state.svelte";
  import { deleteTeam, removeTeamMember, type TeamDetail } from "#lib/ts/teams";

  let { team, onleft }: { team: TeamDetail; onleft: () => Promise<void> } = $props();

  let typedName = $state("");
  let confirming = $state(false);
  let busy = $state(false);
  let problem = $state("");

  const isOwner = $derived(team.role === "owner");
  const confirmed = $derived(isOwner ? typedName.trim() === team.name : confirming);

  async function leave() {
    if (!isOwner && !confirming) {
      confirming = true;
      return;
    }
    if (!confirmed || !app.account) return;
    busy = true;
    problem = "";
    try {
      if (isOwner) await deleteTeam(team.id);
      else await removeTeamMember(team.id, app.account.user_id);
      await onleft();
    } catch (error) {
      problem = errorMessage(error);
    } finally {
      busy = false;
    }
  }
</script>

<div class="flex flex-col gap-3 text-xs">
  <p class="text-[var(--color-ink-muted)]">
    {isOwner
      ? "This deletes the team and everything in its drive for good. It skips the trash. To leave instead, make someone else the owner under Members first."
      : "You lose access to everything in this team until someone adds you again. The work you made here stays with the team."}
  </p>
  {#if isOwner}
    <label class="flex flex-col gap-1.5 font-medium">
      Type {team.name} to confirm
      <input class="field w-full px-3 py-2 text-sm font-normal" autocomplete="off" bind:value={typedName} />
    </label>
  {/if}
  {#if problem}<p class="text-[var(--color-danger)]" role="alert">{problem}</p>{/if}
  <div class="flex justify-end gap-2">
    {#if confirming}<button class="btn btn-ghost" onclick={() => (confirming = false)}>Cancel</button>{/if}
    <button class="btn btn-danger" disabled={busy || (isOwner && !confirmed)} onclick={leave}>
      {isOwner ? "Delete for good" : confirming ? "Yes, leave" : "Leave team"}
    </button>
  </div>
</div>
