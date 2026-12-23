<script lang="ts">
  import { untrack } from "svelte";
  import { errorMessage } from "#lib/ts/api";
  import { DEFAULT_TEAM_ICON } from "#lib/ts/team-icon-groups";
  import { roleDescriptions, roleLabels, updateTeam, type DefaultRole, type TeamChanges, type TeamDetail, type TeamSummary } from "#lib/ts/teams";
  import TeamIconPicker from "./TeamIconPicker.svelte";
  import TeamOverviewPanel from "./TeamOverviewPanel.svelte";

  let { team, canManage, onsaved }: { team: TeamDetail; canManage: boolean; onsaved: (summary: TeamSummary) => void } = $props();

  const MAX_DESCRIPTION_LENGTH = 300;
  const labelClass = "flex flex-col gap-1.5 text-xs font-medium text-[var(--color-ink-muted)]";
  const inputClass = "field w-full px-3 py-2 text-sm font-normal text-[var(--color-ink)]";
  const defaultRoles: DefaultRole[] = ["member", "viewer"];

  function formFor(source: TeamSummary): Required<TeamChanges> {
    return {
      name: source.name,
      description: source.description ?? "",
      icon: source.icon ?? DEFAULT_TEAM_ICON,
      color: source.color ?? "",
      namespace: source.namespace ?? "",
      default_role: source.default_role ?? "member",
    };
  }

  let form = $state(untrack(() => formFor(team)));
  let saving = $state(false);
  let problem = $state("");
  let saved = $state(false);

  const namespaceLocked = $derived(team.overview.packages > 0);
  const changes = $derived.by((): TeamChanges => {
    const current = formFor(team);
    const names = Object.keys(current) as (keyof TeamChanges)[];
    return Object.fromEntries(names.filter((name) => form[name] !== current[name]).map((name) => [name, form[name]])) as TeamChanges;
  });
  const hasChanges = $derived(Object.keys(changes).length > 0);

  function discard() {
    form = formFor(team);
    problem = "";
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (saving || !hasChanges) return;
    saving = true;
    problem = "";
    try {
      const summary = await updateTeam(team.id, changes);
      form = formFor(summary);
      onsaved(summary);
      saved = true;
    } catch (error) {
      problem = errorMessage(error);
    } finally {
      saving = false;
    }
  }
</script>

<div class="flex flex-col gap-5">
  {#if canManage}
    <form class="flex flex-col gap-4" onsubmit={save}>
      <TeamIconPicker bind:icon={form.icon} bind:color={form.color}>
        <label class={labelClass}>
          Team name
          <input required maxlength="80" class={inputClass} bind:value={form.name} />
        </label>
      </TeamIconPicker>

      <label class={labelClass}>
        Description
        <textarea rows="2" maxlength={MAX_DESCRIPTION_LENGTH} class="{inputClass} h-auto resize-none" bind:value={form.description} placeholder="What is this team for?"></textarea>
      </label>

      <label class={labelClass}>
        Namespace
        <input required maxlength="60" autocomplete="off" spellcheck="false" disabled={namespaceLocked} class="{inputClass} font-mono disabled:opacity-60" bind:value={form.namespace} />
        <span class="font-normal">
          Packages from this team are imported as <code>@{form.namespace || "name"}/package:version</code>.
          {namespaceLocked ? "It is fixed because the team has published packages." : "It is fixed once the team publishes a package."}
        </span>
      </label>

      <label class={labelClass}>
        Role for new members
        <select class={inputClass} bind:value={form.default_role}>
          {#each defaultRoles as role (role)}
            <option value={role}>{roleLabels[role]}</option>
          {/each}
        </select>
        <span class="font-normal">{roleDescriptions[form.default_role]}.</span>
      </label>

      <div class="flex items-center justify-end gap-2">
        <p class="mr-auto text-xs {problem ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}" role="status">
          {problem || (hasChanges ? "You have unsaved changes." : saved ? "Settings saved." : "")}
        </p>
        <button type="button" class="btn btn-secondary" disabled={saving || !hasChanges} onclick={discard}>Discard</button>
        <button type="submit" class="btn btn-primary" disabled={saving || !hasChanges || !form.name.trim()}>{saving ? "Saving..." : "Save"}</button>
      </div>
    </form>
  {:else if team.description}
    <p class="whitespace-pre-line text-sm">{team.description}</p>
  {/if}

  <TeamOverviewPanel {team} />
</div>
