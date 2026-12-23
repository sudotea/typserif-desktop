<script lang="ts">
  import { errorMessage } from "#lib/ts/api";
  import { createTeam } from "#lib/ts/teams";
  import Modal from "../Modal.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let name = $state("");
  let problem = $state("");
  let saving = $state(false);

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    saving = true;
    problem = "";
    try {
      await createTeam(name.trim());
      onclose();
    } catch (error) {
      problem = errorMessage(error);
    } finally {
      saving = false;
    }
  }
</script>

<Modal title="New team" icon="ph:users-four" {onclose}>
  <form id="create-team-form" class="flex flex-col gap-3 text-xs" onsubmit={submit}>
    <p class="text-[var(--color-ink-muted)]">A team has its own drive. You will be its owner and can add people to it.</p>
    <label class="flex flex-col gap-1.5">
      <span class="font-medium text-[var(--color-ink-muted)]">Team name</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input autofocus required maxlength="80" class="field w-full px-3 py-2 text-sm" bind:value={name} placeholder="Thesis group" />
    </label>
    {#if problem}<p class="text-[var(--color-danger)]" role="alert">{problem}</p>{/if}
  </form>

  {#snippet footer()}
    <button class="btn btn-ghost" onclick={onclose}>Cancel</button>
    <button type="submit" form="create-team-form" class="btn btn-primary" disabled={saving || !name.trim()}>
      {saving ? "Creating..." : "Create team"}
    </button>
  {/snippet}
</Modal>
