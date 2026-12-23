<script lang="ts">
  import { untrack } from "svelte";
  import { errorMessage } from "#lib/ts/api";
  import { addTeamMember, roleDescriptions, roleLabels, type AssignableRole, type TeamDetail, type TeamMember } from "#lib/ts/teams";
  import TeamMemberRow from "./TeamMemberRow.svelte";

  let { team, canManage, onchanged }: { team: TeamDetail; canManage: boolean; onchanged: (members: TeamMember[]) => void } = $props();

  let email = $state("");
  let role = $state<AssignableRole>(untrack(() => team.default_role ?? "member"));
  let busy = $state(false);
  let problem = $state("");

  const roles = $derived<AssignableRole[]>(team.role === "owner" ? ["admin", "member", "viewer"] : ["member", "viewer"]);
  const full = $derived(team.max_members > 0 && team.members.length >= team.max_members);

  async function run(action: () => Promise<TeamMember[]>): Promise<boolean> {
    if (busy) return false;
    busy = true;
    problem = "";
    try {
      onchanged(await action());
      return true;
    } catch (error) {
      problem = errorMessage(error);
      return false;
    } finally {
      busy = false;
    }
  }

  async function addMember(event: SubmitEvent) {
    event.preventDefault();
    if (await run(() => addTeamMember(team.id, email.trim(), role))) email = "";
  }
</script>

<div class="flex flex-col gap-4">
  {#if canManage}
    <form class="flex flex-col gap-1.5 text-xs" onsubmit={addMember}>
      <div class="flex items-center gap-2">
        <input required class="field min-w-0 flex-1 px-3 py-2 text-sm" bind:value={email} disabled={full} placeholder="Email" aria-label="Email of the person to add" />
        <select class="field w-auto shrink-0 px-2 py-2 text-xs" bind:value={role} aria-label="Role">
          {#each roles as option (option)}
            <option value={option}>{roleLabels[option]}</option>
          {/each}
        </select>
        <button type="submit" class="btn btn-primary" disabled={busy || full || !email.trim()}>Add</button>
      </div>
      <p class="text-[var(--color-ink-muted)]">
        {full ? `This team has reached the limit of ${team.max_members} members.` : `${roleDescriptions[role]}.`}
      </p>
    </form>
  {/if}

  {#if problem}<p class="text-xs text-[var(--color-danger)]" role="alert">{problem}</p>{/if}

  <div>
    {#each team.members as member (member.user_id)}
      <TeamMemberRow {team} {member} {roles} {canManage} {busy} {run} />
    {/each}
  </div>
</div>
