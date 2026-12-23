<script lang="ts">
  import PromptModal from "#lib/components/PromptModal.svelte";
  import { errorMessage } from "#lib/ts/api";
  import type { LabelTools } from "#lib/ts/editor/labels/label-tools.svelte";

  let { tools, label }: { tools: LabelTools; label: string } = $props();

  let problem = $state("");
  let uses = $state<{ uses: number; files: number } | null>(null);

  $effect(() => {
    tools.usesOf(label).then((found) => (uses = found), () => {});
  });

  async function rename(newLabel: string) {
    problem = "";
    try {
      await tools.rename(label, newLabel);
    } catch (error) {
      problem = errorMessage(error);
    }
  }
</script>

<PromptModal title="Rename label" label="New name" icon="ph:tag" value={label} confirmLabel="Rename" onsubmit={rename} onclose={() => (tools.renaming = null)}>
  {#if problem}
    <p class="text-xs text-[var(--color-danger)]">{problem}</p>
  {:else if uses}
    <p class="text-xs text-[var(--color-ink-muted)]">Used {uses.uses} {uses.uses === 1 ? "time" : "times"} in {uses.files} {uses.files === 1 ? "file" : "files"}. All of them change.</p>
  {/if}
</PromptModal>
