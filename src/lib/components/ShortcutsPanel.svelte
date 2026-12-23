<script lang="ts">
  import Modal from "#lib/components/Modal.svelte";
  import { platformKeys } from "#lib/ts/platform";
  import { HOTKEY_DEFS, hotkeyText } from "#lib/ts/hotkeys";

  let { onclose, oncustomize }: { onclose: () => void; oncustomize: () => void } = $props();

  const navigation = [
    { label: "Go to definition", keys: platformKeys("F12 or Ctrl+click") },
    { label: "Rename a label, citation or symbol", keys: "F2" },
    { label: "Find references", keys: "Shift+F12" },
    { label: "Move a section in the outline", keys: platformKeys("Alt+Up or Alt+Down") },
  ];

  const groups = [...new Set(HOTKEY_DEFS.map((hotkey) => hotkey.group))];
</script>

<Modal title="Keyboard shortcuts" icon="ph:keyboard" width="max-w-2xl" {onclose}>
  <div class="grid gap-x-8 gap-y-4 sm:grid-cols-2">
    {#each groups as group (group)}
      <section>
        <h3 class="section-label mb-1">{group}</h3>
        {#each HOTKEY_DEFS.filter((hotkey) => hotkey.group === group) as hotkey (hotkey.id)}
          <p class="flex items-center justify-between gap-3 py-1 text-xs">
            <span>{hotkey.label}</span>
            <kbd class="shrink-0 rounded border border-[var(--color-line)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--color-ink-muted)]">{hotkeyText(hotkey.id)}</kbd>
          </p>
        {/each}
      </section>
    {/each}
    <section>
      <h3 class="section-label mb-1">Navigation</h3>
      {#each navigation as shortcut (shortcut.label)}
        <p class="flex items-center justify-between gap-3 py-1 text-xs">
          <span>{shortcut.label}</span>
          <kbd class="shrink-0 rounded border border-[var(--color-line)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--color-ink-muted)]">{shortcut.keys}</kbd>
        </p>
      {/each}
    </section>
  </div>
  {#snippet footer()}
    <button class="btn" onclick={oncustomize}>Change shortcuts</button>
  {/snippet}
</Modal>
