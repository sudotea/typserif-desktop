const isMac =
  typeof navigator !== "undefined" &&
  /mac/i.test(navigator.platform ?? navigator.userAgent);

export function formatKeys(combo: string): string[] {
  const variants = combo.split(",");
  const preferred =
    variants.find((variant) =>
      isMac ? variant.includes("command") : !variant.includes("command"),
    ) ?? variants[0];

  return preferred.split("+").map((part) => {
    switch (part) {
      case "command":
        return "⌘";
      case "ctrl":
        return "Ctrl";
      case "alt":
        return isMac ? "⌥" : "Alt";
      case "shift":
        return "Shift";
      case "esc":
        return "Esc";
      case "space":
        return "Space";
      case "up":
        return "↑";
      case "down":
        return "↓";
      case "left":
        return "←";
      case "right":
        return "→";
      default:
        return part.length === 1 ? part.toUpperCase() : part;
    }
  });
}

export interface HotkeyItem {
  id?: string;
  label: string;
  keys: string | string[];
  customized?: boolean;
}

export const fixedHotkeyGroups: { title: string; items: HotkeyItem[] }[] = [
  {
    title: "File browser",
    items: [
      { keys: ["F2"], label: "Rename selected entry" },
      { keys: ["Delete"], label: "Delete selected entries" },
      { keys: ["Esc"], label: "Cancel rename or clear selection" },
    ],
  },
  {
    title: "Image viewer",
    items: [
      { keys: ["←"], label: "Previous image" },
      { keys: ["→"], label: "Next image" },
      { keys: ["Esc"], label: "Close viewer" },
    ],
  },
  {
    title: "General",
    items: [{ keys: ["Esc"], label: "Close dialog" }],
  },
];
