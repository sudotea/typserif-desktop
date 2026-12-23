import type { CreateOption, MenuAction, MenuGroup } from "#lib/ts/menu-actions";

const MENU_ITEMS = ["Document", "Project", "Drawing", "Folder"];

interface WorkspaceMenuOptions {
  canCreate: boolean;
  uploadLabel: string;
  upload: () => void;
  createItems: CreateOption[];
  selectAll: (() => void) | null;
  refresh: () => void;
  extraActions?: MenuAction[];
}

export function workspaceMenuGroups(options: WorkspaceMenuOptions): MenuGroup[] {
  const viewActions: MenuAction[] = [
    ...(options.selectAll ? [{ label: "Select all", icon: "mdi:select-all", run: options.selectAll }] : []),
    { label: "Refresh", icon: "mdi:refresh", run: options.refresh },
    ...(options.extraActions ?? []),
  ];
  const creating: MenuGroup[] = [
    { actions: [{ label: options.uploadLabel, icon: "mdi:tray-arrow-up", color: "text-[var(--color-accent)]", run: options.upload }] },
    { title: "New", icon: "mdi:plus", actions: options.createItems.filter((item) => MENU_ITEMS.includes(item.label)) },
  ];
  return [...(options.canCreate ? creating : []), { actions: viewActions }];
}
