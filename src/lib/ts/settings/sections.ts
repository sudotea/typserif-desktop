export type Section =
  | "files"
  | "appearance"
  | "editor"
  | "accessibility"
  | "account"
  | "citations"
  | "snippets"
  | "public-links"
  | "git"
  | "system"
  | "lsp"
  | "hotkeys"
  | "about";

export const sections: { id: Section; label: string; icon: string }[] = [
  { id: "files", label: "Files", icon: "ph:folder" },
  { id: "appearance", label: "Appearance", icon: "ph:palette" },
  { id: "editor", label: "Editor", icon: "ph:code" },
  { id: "accessibility", label: "Accessibility", icon: "ph:wheelchair" },
  { id: "account", label: "Account", icon: "ph:user-circle" },
  { id: "citations", label: "Citations", icon: "ph:quotes" },
  { id: "snippets", label: "Snippets", icon: "ph:text-aa" },
  { id: "public-links", label: "Public links", icon: "ph:globe" },
  { id: "git", label: "Git", icon: "ph:git-branch" },
  { id: "system", label: "System", icon: "ph:desktop-tower" },
  { id: "lsp", label: "Language Server", icon: "ph:plugs-connected" },
  { id: "hotkeys", label: "Hotkeys", icon: "ph:keyboard" },
  { id: "about", label: "About", icon: "ph:info" },
];
