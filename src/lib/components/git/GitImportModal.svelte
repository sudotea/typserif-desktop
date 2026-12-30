<script lang="ts">
  import Modal from "../Modal.svelte";
  import GitLinkForm from "./GitLinkForm.svelte";
  import { previewGitImport, repositoryName, type GitLinkRequest } from "#lib/ts/git";

  let {
    cloud,
    onimport,
    onclose,
  }: {
    cloud: boolean;
    onimport: (name: string, request: GitLinkRequest) => Promise<void>;
    onclose: () => void;
  } = $props();

  let repoUrl = $state("");
  let projectName = $state("");
  let nameEdited = $state(false);

  $effect(() => {
    const suggested = repositoryName(repoUrl);
    if (!nameEdited) projectName = suggested;
  });

  const importProject = (request: GitLinkRequest) => onimport(projectName.trim(), request);

  const intro = $derived(
    cloud
      ? "Copies a folder of a Git repository into a new cloud project. It is not linked to the repository."
      : "Create a project from a folder in a Git repository and keep it in sync.",
  );
</script>

<Modal title="Import from Git" icon="ph:git-branch" width="max-w-[620px]" {onclose}>
  <GitLinkForm
    {intro}
    submitLabel="Import project"
    showReplaceOption={false}
    ready={projectName.trim().length > 0}
    onpreview={previewGitImport}
    onsubmit={importProject}
    bind:repoUrl
  >
    <label class="flex flex-col gap-1.5">
      <span class="font-medium text-[var(--color-ink-muted)]">Project name</span>
      <input
        bind:value={projectName}
        oninput={() => (nameEdited = projectName.trim().length > 0)}
        placeholder="My paper"
        class="field text-sm"
      />
    </label>
  </GitLinkForm>

  {#snippet footer()}
    <button class="btn btn-secondary" onclick={onclose}>Cancel</button>
  {/snippet}
</Modal>
