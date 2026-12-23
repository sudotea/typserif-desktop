<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount, tick } from "svelte";
  import type { MenuAction, MenuGroup } from "#lib/ts/menu-actions";
  import { clampMenu, placeSubmenu } from "#lib/ts/menu-position";

  interface Props {
    groups: MenuGroup[];
    x: number;
    y: number;
    onclose: () => void;
  }

  let { groups, x, y, onclose }: Props = $props();

  let menuElement: HTMLDivElement;
  let openGroup = $state<number | null>(null);

  onMount(() => menuElement.focus({ preventScroll: true }));

  function run(action: MenuAction) {
    onclose();
    action.run();
  }

  function closeWhenOutside(event: Event) {
    if (!menuElement.contains(event.target as Node)) onclose();
  }

  function itemsIn(menu: Element) {
    return [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')].filter((item) => item.closest('[role="menu"]') === menu);
  }

  async function openSubmenu(row: HTMLElement) {
    openGroup = Number(row.dataset.group);
    await tick();
    row.parentElement?.querySelector<HTMLButtonElement>('[role="menu"] [role="menuitem"]')?.focus();
  }

  function closeSubmenu() {
    const row = menuElement.querySelector<HTMLButtonElement>(`[data-group="${openGroup}"]`);
    openGroup = null;
    row?.focus();
  }

  function moveFocus(event: KeyboardEvent) {
    if (!["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight"].includes(event.key)) return;
    event.preventDefault();
    const focused = document.activeElement as HTMLElement;
    const menu = focused.closest('[role="menu"]') ?? menuElement;
    if (event.key === "ArrowRight") {
      if (focused.dataset.group) openSubmenu(focused);
      return;
    }
    if (event.key === "ArrowLeft") {
      if (menu !== menuElement) closeSubmenu();
      return;
    }
    const items = itemsIn(menu);
    const current = items.indexOf(focused as HTMLButtonElement);
    const next = event.key === "ArrowDown" ? current + 1 : current < 0 ? items.length - 1 : current - 1 + items.length;
    items[next % items.length]?.focus();
  }
</script>

<svelte:window
  onpointerdown={closeWhenOutside}
  onwheel={closeWhenOutside}
  onresize={onclose}
  onkeydown={(event) => event.key === "Escape" && onclose()}
/>

{#snippet actionRow(action: MenuAction)}
  <button role="menuitem" class="menu-item px-2.5 py-1 outline-none focus-visible:bg-[var(--color-surface-sunken)]" onclick={() => run(action)}>
    <Icon icon={action.icon} class="shrink-0 text-sm {action.color ?? 'text-[var(--color-ink-muted)]'}" />
    <span class="truncate">{action.label}</span>
  </button>
{/snippet}

<div
  bind:this={menuElement}
  {@attach clampMenu}
  class="menu fixed z-[100] w-44 p-1"
  style="left: {x}px; top: {y}px; outline: none"
  role="menu"
  tabindex="-1"
  aria-label="Workspace actions"
  onkeydown={moveFocus}
  oncontextmenu={(event) => event.preventDefault()}
>
  {#each groups as group, index (index)}
    {#if group.title}
      <div class="relative" role="none" onpointerenter={() => (openGroup = index)} onpointerleave={() => (openGroup = null)}>
        <button
          role="menuitem"
          class="menu-item px-2.5 py-1 outline-none focus-visible:bg-[var(--color-surface-sunken)] {openGroup === index ? 'bg-[var(--color-surface-sunken)]' : ''}"
          data-group={index}
          aria-haspopup="menu"
          aria-expanded={openGroup === index}
          onclick={() => (openGroup = index)}
        >
          {#if group.icon}<Icon icon={group.icon} class="shrink-0 text-sm text-[var(--color-ink-muted)]" />{/if}
          <span class="truncate">{group.title}</span>
          <Icon icon="mdi:chevron-right" class="ml-auto shrink-0 text-sm text-[var(--color-ink-muted)]" />
        </button>
        {#if openGroup === index}
          <div {@attach placeSubmenu} class="menu absolute -top-1 left-full w-max min-w-40 p-1" role="menu" aria-label={group.title}>
            {#each group.actions as action (action.label)}
              {@render actionRow(action)}
            {/each}
          </div>
        {/if}
      </div>
    {:else}
      {#if index > 0}
        <div class="menu-separator"></div>
      {/if}
      {#each group.actions as action (action.label)}
        {@render actionRow(action)}
      {/each}
    {/if}
  {/each}
</div>
