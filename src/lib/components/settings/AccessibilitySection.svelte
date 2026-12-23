<script lang="ts">
  import ChoiceButton from "./ChoiceButton.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import { app, applyContrast, applyReduceMotion, applyTextScale, type TextScale } from "#lib/ts/state.svelte";

  const textScaleOptions: { value: TextScale; label: string }[] = [
    { value: "small", label: "Small" },
    { value: "default", label: "Default" },
    { value: "large", label: "Large" },
    { value: "xlarge", label: "Extra large" },
  ];
</script>

<SettingsHeader title="Accessibility" description="Make the app easier to read and calmer to use." icon="ph:wheelchair" />
<SettingsCard>
  <SettingsRow label="Text size" description="Scales text and controls throughout the app.">
    <div class="flex rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-sunken)] p-0.5">
      {#each textScaleOptions as option}
        <ChoiceButton active={app.textScale === option.value} label={option.label} onclick={() => applyTextScale(option.value)} />
      {/each}
    </div>
  </SettingsRow>
  <SettingsRow label="Reduce motion" description="Shortens transitions and animations.">
    <ToggleSwitch label="Reduce motion" checked={app.reduceMotion} onchange={applyReduceMotion} />
  </SettingsRow>
  <SettingsRow label="High contrast" description="Stronger text, borders, backgrounds and focus outlines.">
    <ToggleSwitch label="High contrast" checked={app.contrast === "high"} onchange={(value) => applyContrast(value ? "high" : "normal")} />
  </SettingsRow>
</SettingsCard>
