<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { ThemeDraft } from "#lib/ts/custom-themes";
  import { parseThemeYaml } from "#lib/ts/theme-yaml";

  let { onload, onproblem }: { onload: (draft: ThemeDraft) => void; onproblem: (message: string) => void } = $props();

  let fileInput: HTMLInputElement;

  async function upload(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      onload(parseThemeYaml(await file.text(), file.name));
      onproblem("");
    } catch (error) {
      onproblem((error as Error).message);
    }
  }
</script>

<button type="button" class="btn btn-secondary" onclick={() => fileInput.click()}>
  <Icon icon="mdi:upload" /> Upload YAML
</button>
<input bind:this={fileInput} type="file" accept=".yml,.yaml,application/yaml,text/yaml" class="hidden" onchange={upload} />
