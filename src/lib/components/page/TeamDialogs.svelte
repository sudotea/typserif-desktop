<script lang="ts">
  import CreateTeamModal from "#lib/components/teams/CreateTeamModal.svelte";
  import TeamSettingsModal from "#lib/components/teams/TeamSettingsModal.svelte";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";

  const dialog = $derived(dialogs.current);
</script>

{#if dialog.kind === "new-team"}
  <CreateTeamModal onclose={close} />
{:else if dialog.kind === "team-settings"}
  <TeamSettingsModal teamId={dialog.teamId} onclose={close} />
{/if}
