<script lang="ts">
  import HotkeyGroup from "./HotkeyGroup.svelte";
  import SettingsHeader from "./SettingsHeader.svelte";
  import {
    HOTKEY_DEFS,
    comboFromEvent,
    isCustomized,
    keysFor,
    rebindHotkey,
    resetHotkey,
  } from "#lib/ts/hotkeys";
  import { fixedHotkeyGroups } from "#lib/ts/settings/hotkey-labels";

  let editingId = $state<string | null>(null);
  let hotkeyVersion = $state(0);

  const editableHotkeyGroups = $derived.by(() => {
    hotkeyVersion;
    const groups = new Map<string, typeof HOTKEY_DEFS>();
    for (const def of HOTKEY_DEFS) {
      if (!groups.has(def.group)) groups.set(def.group, []);
      groups.get(def.group)!.push(def);
    }
    return Array.from(groups.entries()).map(([title, defs]) => ({
      title,
      items: defs.map((def) => ({
        id: def.id,
        label: def.label,
        keys: keysFor(def.id),
        customized: isCustomized(def.id),
      })),
    }));
  });

  $effect(() => {
    if (!editingId) return;
    const id = editingId;

    function handleCapture(event: KeyboardEvent) {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") {
        editingId = null;
        return;
      }
      const combo = comboFromEvent(event);
      if (!combo) return;
      rebindHotkey(id, combo);
      hotkeyVersion++;
      editingId = null;
    }

    window.addEventListener("keydown", handleCapture, true);
    return () => window.removeEventListener("keydown", handleCapture, true);
  });

  function reset(id: string) {
    resetHotkey(id);
    hotkeyVersion++;
  }
</script>

<SettingsHeader title="Hotkeys" description="Click the pencil next to a shortcut and press a new key combination. Press Esc to cancel." icon="ph:keyboard" />
<div class="flex flex-col gap-4">
  {#each editableHotkeyGroups as group}
    <HotkeyGroup title={group.title} items={group.items} {editingId} onedit={(id) => (editingId = id)} onreset={reset} />
  {/each}
  {#each fixedHotkeyGroups as group}
    <HotkeyGroup title={group.title} items={group.items} />
  {/each}
</div>
