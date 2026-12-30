<script lang="ts">
  import Icon from "@iconify/svelte";
  import ChoiceButton from "./ChoiceButton.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ThemeCollection from "../themes/ThemeCollection.svelte";
  import {
    app,
    applyAccent,
    applyColorTheme,
    applyTheme,
    colorThemes,
    type ThemePreference,
  } from "#lib/ts/state.svelte";

  const accentPresets = [
    "#3b6cf6",
    "#7c5cfc",
    "#22b573",
    "#f2994a",
    "#ec4899",
    "#14b8a6",
  ];
</script>

<SettingsHeader title="Appearance" description="The same themes as Typserif, in light or dark." icon="ph:palette" />
<div class="flex flex-col gap-4">
  <SettingsCard title="Theme">
    <SettingsRow label="Mode" description="System follows your operating system and updates live.">
      <div class="flex rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-sunken)] p-0.5">
        {#each [["light", "Light", "ph:sun"], ["dark", "Dark", "ph:moon"], ["system", "System", "ph:desktop"]] as [value, label, icon]}
          <ChoiceButton active={app.themePreference === value} {label} {icon} onclick={() => applyTheme(value as ThemePreference)} />
        {/each}
      </div>
    </SettingsRow>
    <SettingsRow label="Color theme" description="Kept for each account.">
      <div class="flex flex-wrap rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-sunken)] p-0.5">
        {#each colorThemes as entry}
          <ChoiceButton active={app.colorTheme === entry.id} label={entry.label} icon={entry.icon} onclick={() => applyColorTheme(entry.id)} />
        {/each}
      </div>
    </SettingsRow>
    <ThemeCollection />
    <SettingsRow label="Accent color" description="Overrides the theme's accent color.">
      <button
        class="flex h-6 w-6 items-center justify-center rounded-full border transition
          {app.accent === null
          ? 'border-[var(--color-accent)] text-[var(--color-accent)]'
          : 'border-[var(--color-line)] text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}"
        title="Use the theme accent"
        aria-label="Use the theme accent"
        onclick={() => applyAccent(null)}
      >
        <Icon icon="ph:arrow-counter-clockwise" class="text-xs" />
      </button>
      {#each accentPresets as preset}
        <button
          class="h-6 w-6 rounded-full border-2 transition {app.accent === preset ? 'border-[var(--color-ink)]' : 'border-transparent hover:opacity-80'}"
          style="background-color: {preset}"
          title={preset}
          aria-label={`Accent ${preset}`}
          onclick={() => applyAccent(preset)}
        ></button>
      {/each}
      <input
        type="color"
        class="h-6 w-6 cursor-pointer rounded-full border border-[var(--color-line)] bg-transparent p-0"
        value={app.accent ?? "#1e66f5"}
        title="Custom color"
        oninput={(event) => applyAccent((event.target as HTMLInputElement).value)}
      />
    </SettingsRow>
  </SettingsCard>
</div>
