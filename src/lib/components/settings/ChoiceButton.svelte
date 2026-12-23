<script lang="ts">
  import Icon from "@iconify/svelte";

  interface Props {
    active: boolean;
    label: string;
    icon?: string;
    onclick: () => void;
  }

  let { active, label, icon, onclick }: Props = $props();
</script>

<button
  class="flex h-7 items-center gap-1.5 rounded-md px-2.5 text-xs transition
    {active
    ? 'bg-[var(--color-surface-raised)] font-medium text-[var(--color-ink)] shadow-sm'
    : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
  {onclick}
>
  {#if icon}
    <Icon {icon} class="text-sm" />
  {/if}
  {label}
</button>
