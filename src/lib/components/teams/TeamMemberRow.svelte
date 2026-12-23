<script lang="ts">
  import Icon from "@iconify/svelte";
  import { app } from "#lib/ts/state.svelte";
  import { changeTeamRole, removeTeamMember, roleLabels, transferTeam, type AssignableRole, type TeamDetail, type TeamMember } from "#lib/ts/teams";
  import PersonRow from "../sharing/PersonRow.svelte";

  interface Props {
    team: TeamDetail;
    member: TeamMember;
    roles: AssignableRole[];
    canManage: boolean;
    busy: boolean;
    run: (action: () => Promise<TeamMember[]>) => Promise<boolean>;
  }

  let { team, member, roles, canManage, busy, run }: Props = $props();

  let confirming = $state<"owner" | "remove" | null>(null);

  const isOwner = $derived(team.role === "owner");
  const isSelf = $derived(member.user_id === app.account?.user_id);
  const editable = $derived(canManage && !isSelf && member.role !== "owner" && (isOwner || member.role !== "admin"));

  async function changeRole(event: Event & { currentTarget: HTMLSelectElement }) {
    const select = event.currentTarget;
    const changed = await run(() => changeTeamRole(team.id, member.user_id, select.value as AssignableRole));
    if (!changed) select.value = member.role;
  }

  async function removeMember(): Promise<TeamMember[]> {
    await removeTeamMember(team.id, member.user_id);
    return team.members.filter((other) => other.user_id !== member.user_id);
  }

  function confirm() {
    const action = confirming;
    confirming = null;
    run(action === "owner" ? () => transferTeam(team.id, member.user_id) : removeMember);
  }
</script>

<PersonRow name={member.username} email={member.email}>
  {#if editable}
    <select class="field w-auto shrink-0 px-2 py-1 text-xs" value={member.role} disabled={busy} onchange={changeRole} aria-label="Role of {member.username}">
      {#each roles as role (role)}
        <option value={role}>{roleLabels[role]}</option>
      {/each}
    </select>
    {#if isOwner}
      <button class="icon-btn icon-btn-sm" disabled={busy} title="Make owner" aria-label="Make {member.username} the owner" onclick={() => (confirming = "owner")}>
        <Icon icon="ph:crown" />
      </button>
    {/if}
    <button class="icon-btn icon-btn-sm" disabled={busy} title="Remove from team" aria-label="Remove {member.username}" onclick={() => (confirming = "remove")}>
      <Icon icon="ph:x" />
    </button>
  {:else}
    <span class="text-xs text-[var(--color-ink-muted)]">{roleLabels[member.role]}</span>
  {/if}
</PersonRow>
{#if confirming}
  <div class="my-1 flex items-center gap-2 rounded-md bg-[var(--color-warning)]/10 px-3 py-2 text-xs">
    <span class="flex-1">
      {confirming === "owner" ? `Make ${member.username} the owner? You will become an admin.` : `Remove ${member.username} from the team?`}
    </span>
    <button class="btn btn-ghost h-6 px-2" onclick={() => (confirming = null)}>Cancel</button>
    <button class="btn btn-danger h-6 px-2" onclick={confirm}>{confirming === "owner" ? "Make owner" : "Remove"}</button>
  </div>
{/if}
