<script lang="ts">
  import { untrack } from "svelte";
  import Icon from "@iconify/svelte";
  import Modal from "../Modal.svelte";
  import ChoiceButton from "../settings/ChoiceButton.svelte";
  import ColorField from "./ColorField.svelte";
  import ThemePreview from "./ThemePreview.svelte";
  import YamlUploadButton from "./YamlUploadButton.svelte";
  import { builtinPalettesOf } from "#lib/ts/builtin-palettes";
  import { appColorFields, cloneDraft, editorColorFields, type Mode, type PaletteKey, type ThemeDraft } from "#lib/ts/custom-themes";
  import { focusOnMount } from "#lib/ts/focus-on-mount";
  import { colorThemes } from "#lib/ts/state.svelte";
  import { downloadTheme } from "#lib/ts/theme-library";
  import { MAX_THEME_NAME_LENGTH } from "#lib/ts/theme-yaml";

  interface Props {
    title: string;
    theme: ThemeDraft;
    onsave: (draft: ThemeDraft) => Promise<void>;
    onclose: () => void;
  }

  let { title, theme, onsave, onclose }: Props = $props();

  const modes: { id: Mode; label: string; icon: string }[] = [
    { id: "light", label: "Light", icon: "ph:sun" },
    { id: "dark", label: "Dark", icon: "ph:moon" },
  ];

  let draft = $state(cloneDraft(untrack(() => theme)));
  let mode = $state<Mode>("light");
  let saving = $state(false);
  let problem = $state("");

  const canSave = $derived(draft.name.trim().length > 0 && !saving);

  function startFrom(event: Event) {
    const select = event.currentTarget as HTMLSelectElement;
    if (!select.value) return;
    draft = { name: draft.name, ...builtinPalettesOf(select.value) };
    select.value = "";
  }

  async function download() {
    try {
      await downloadTheme(draft);
    } catch (error) {
      problem = error instanceof Error ? error.message : String(error);
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!canSave) return;
    saving = true;
    problem = "";
    try {
      await onsave({ ...cloneDraft(draft), name: draft.name.trim() });
    } catch (error) {
      problem = error instanceof Error ? error.message : String(error);
    }
    saving = false;
  }
</script>

{#snippet colorGroup(heading: string, fields: readonly { key: PaletteKey; label: string }[])}
  <fieldset>
    <legend class="section-label mb-2">{heading}</legend>
    <div class="grid gap-2 sm:grid-cols-2">
      {#each fields as field (field.key)}
        <ColorField label={field.label} bind:value={draft[mode][field.key]} />
      {/each}
    </div>
  </fieldset>
{/snippet}

<Modal {title} icon="ph:palette" width="max-w-4xl" {onclose}>
  <form id="theme-editor-form" class="flex flex-col gap-5" onsubmit={submit}>
    <div class="flex flex-wrap items-end gap-2">
      <label class="flex min-w-48 flex-1 flex-col gap-1.5 text-xs">
        <span class="font-medium text-[var(--color-ink-muted)]">Name</span>
        <input use:focusOnMount class="field text-sm" bind:value={draft.name} maxlength={MAX_THEME_NAME_LENGTH} placeholder="Nord" />
      </label>
      <select class="field field-sm h-8 w-auto" aria-label="Start from a built-in theme" onchange={startFrom}>
        <option value="">Start from...</option>
        {#each colorThemes as builtin (builtin.id)}
          <option value={builtin.id}>{builtin.label}</option>
        {/each}
      </select>
      <YamlUploadButton onload={(uploaded) => (draft = uploaded)} onproblem={(message) => (problem = message)} />
      <button type="button" class="btn btn-secondary" onclick={download}>
        <Icon icon="mdi:download" /> Download YAML
      </button>
    </div>

    <div class="flex self-start rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-sunken)] p-0.5">
      {#each modes as option (option.id)}
        <ChoiceButton active={mode === option.id} label={option.label} icon={option.icon} onclick={() => (mode = option.id)} />
      {/each}
    </div>

    <div class="grid gap-6 md:grid-cols-[1fr_17rem]">
      <div class="flex flex-col gap-5">
        {@render colorGroup("App", appColorFields)}
        {@render colorGroup("Editor", editorColorFields)}
      </div>
      <div class="md:sticky md:top-0 md:self-start">
        <p class="section-label mb-2">Preview</p>
        <ThemePreview palette={draft[mode]} />
      </div>
    </div>
  </form>

  {#snippet footer()}
    {#if problem}
      <p class="mr-auto text-xs text-[var(--color-danger)]">{problem}</p>
    {/if}
    <button class="btn btn-ghost" onclick={onclose}>Cancel</button>
    <button type="submit" form="theme-editor-form" class="btn btn-primary" disabled={!canSave}>
      {saving ? "Saving..." : "Save theme"}
    </button>
  {/snippet}
</Modal>
