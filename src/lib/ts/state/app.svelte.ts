import type * as api from "../api";
import type {
  Account,
  BrowseEntry,
  CloudDocument,
  CloudFile,
  CloudFolder,
  CompileResult,
  Conflict,
  Diagnostic,
  DocumentLink,
  LinkedDocument,
  LinkedProject,
  ProjectSummary,
  Settings,
  TargetInfo,
} from "../api";
import type { CustomTheme } from "../custom-themes";
import type { CollabSession } from "../yjs-client";

export type Scope = "local" | "cloud" | "recent" | "packages" | "templates" | "trash" | "references" | "fonts";

export type View = "files" | "editor" | "drawing" | "pdf" | "file";

export type LspStatus = "off" | "starting" | "on" | "unavailable";

export type ThemePreference = "light" | "dark" | "system";

export type TextScale = "small" | "default" | "large" | "xlarge";

export type ContrastLevel = "normal" | "high";

export type ColorTheme = string;

interface AppState {
  view: View;
  scope: Scope;
  templateDestination: "local" | "cloud";
  settings: Settings | null;
  account: Account | null;
  serverFeatures: string[];
  mirrorFolder: string | null;
  extraSyncFolders: string[];

  currentDir: string;
  entries: BrowseEntry[];
  shortcuts: api.Shortcut[];
  cloudProjects: ProjectSummary[];
  cloudSpaces: api.CloudSpace[];
  cloudSpace: string | null;
  cloudFolder: string | null | "shared";
  cloudFolders: CloudFolder[];
  cloudFolderTree: CloudFolder[];
  cloudDocuments: CloudDocument[];
  cloudDrawings: CloudDocument[];
  cloudFiles: CloudFile[];
  cloudLoading: boolean;
  cloudOffline: boolean;
  wsStatus: string;
  linkedDocuments: LinkedDocument[];
  linkedProjects: LinkedProject[];
  documentLink: DocumentLink | null;

  target: TargetInfo | null;
  activePath: string | null;
  editorContent: string;
  dirty: boolean;
  compiled: CompileResult | null;
  diagnostics: Diagnostic[];
  compiling: boolean;
  lspStatus: LspStatus;

  download: DownloadProgress | null;
  syncing: boolean;
  conflicts: Conflict[];
  collab: CollabSession | null;
  collabIntent: boolean;
  collabStatus: "connecting" | "connected" | "offline" | null;
  collabConflict: Conflict | null;
  status: string;
  error: string;
  theme: "light" | "dark";
  themePreference: ThemePreference;
  colorTheme: ColorTheme;
  customThemes: CustomTheme[];
  accent: string | null;
  textScale: TextScale;
  reduceMotion: boolean;
  contrast: ContrastLevel;
}

export const app = $state<AppState>({
  view: "files",
  scope: "local",
  templateDestination: "local",
  settings: null,
  account: null,
  serverFeatures: [],
  mirrorFolder: null,
  extraSyncFolders: [],

  currentDir: "",
  entries: [],
  shortcuts: [],
  cloudProjects: [],
  cloudSpaces: [],
  cloudSpace: null,
  cloudFolder: null,
  cloudFolders: [],
  cloudFolderTree: [],
  cloudDocuments: [],
  cloudDrawings: [],
  cloudFiles: [],
  cloudLoading: false,
  cloudOffline: false,
  wsStatus: "offline",
  linkedDocuments: [],
  linkedProjects: [],
  documentLink: null,

  target: null,
  activePath: null,
  editorContent: "",
  dirty: false,
  compiled: null,
  diagnostics: [],
  compiling: false,
  lspStatus: "off",

  download: null,
  syncing: false,
  conflicts: [],
  collab: null,
  collabIntent: false,
  collabStatus: null,
  collabConflict: null,
  status: "",
  error: "",
  theme: "light",
  themePreference: "light",
  colorTheme: "catppuccin",
  customThemes: [],
  accent: null,
  textScale: "default",
  reduceMotion: false,
  contrast: "normal",
});

export interface DownloadProgress {
  label: string;
  current: number;
  total: number;
  done: boolean;
}
