<script lang="ts">
  import { onMount } from "svelte";
  import { errorMessage } from "#lib/ts/api";
  import { app } from "#lib/ts/state.svelte";
  import { canManageTeam, fetchTeam, forgetTeam, reloadTeamList, roleLabels, type TeamDetail, type TeamMember, type TeamSummary } from "#lib/ts/teams";
  import Modal from "../Modal.svelte";
  import TeamGeneralSettings from "./TeamGeneralSettings.svelte";
  import TeamLeaveSettings from "./TeamLeaveSettings.svelte";
  import TeamMembersSettings from "./TeamMembersSettings.svelte";

  type Tab = "general" | "members" | "leave";

  let { teamId, onclose }: { teamId: string; onclose: () => void } = $props();

  let team = $state.raw<TeamDetail | null>(null);
  let tab = $state<Tab>("general");
  let problem = $state("");

  const canManage = $derived(team !== null && canManageTeam(team.role));
  const tabs = $derived<{ id: Tab; label: string }[]>([
    { id: "general", label: "General" },
    { id: "members", label: `Members (${team?.members.length ?? 0})` },
    { id: "leave", label: team?.role === "owner" ? "Delete" : "Leave" },
  ]);

  function settingsSaved(summary: TeamSummary) {
    if (team) team = { ...team, ...summary };
    reloadTeamList();
  }

  function membersChanged(members: TeamMember[]) {
    if (!team) return;
    const ownRole = members.find((member) => member.user_id === app.account?.user_id)?.role ?? team.role;
    team = { ...team, members, member_count: members.length, role: ownRole };
    reloadTeamList();
  }

  async function teamLeft() {
    onclose();
    await forgetTeam(teamId);
  }

  onMount(async () => {
    try {
      team = await fetchTeam(teamId);
    } catch (error) {
      problem = errorMessage(error);
    }
  });
</script>

<Modal title={team?.name ?? "Team settings"} icon="ph:users-four" width="max-w-xl" {onclose}>
  {#if !team}
    <p class="text-xs {problem ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">{problem || "Loading team..."}</p>
  {:else}
    <div class="mb-4 flex items-center gap-1 border-b border-[var(--color-line)] pb-2" role="tablist" aria-label="Team settings">
      {#each tabs as option (option.id)}
        <button
          role="tab"
          aria-selected={tab === option.id}
          class="rounded-md px-3 py-1.5 text-xs transition-colors {tab === option.id
            ? 'bg-[var(--color-accent-soft)] font-medium text-[var(--color-ink)]'
            : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}"
          onclick={() => (tab = option.id)}
        >
          {option.label}
        </button>
      {/each}
      <span class="ml-auto text-xs text-[var(--color-ink-muted)]">Your role: {roleLabels[team.role]}</span>
    </div>

    <div class={tab === "general" ? "" : "hidden"}>
      <TeamGeneralSettings {team} {canManage} onsaved={settingsSaved} />
    </div>
    {#if tab === "members"}
      <TeamMembersSettings {team} {canManage} onchanged={membersChanged} />
    {:else if tab === "leave"}
      <TeamLeaveSettings {team} onleft={teamLeft} />
    {/if}
  {/if}
</Modal>
