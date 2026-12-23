import * as api from "#lib/ts/api";
import { pickFiles } from "#lib/ts/import";
import { refreshTarget } from "#lib/ts/state.svelte";
import { typstFigure } from "./captions";
import { relativePathTo } from "./insert";
import { markdownImage } from "./markdown-image";

export interface PickableImage {
  name: string;
  location: string;
  path: string;
  section: string;
  choose: () => Promise<string>;
}

export interface ImageSource {
  isMarkdown: boolean;
  load: () => Promise<PickableImage[]>;
  build: (reference: string, width: string, caption: string) => string;
  addFromDevice?: () => Promise<string[]>;
}

const SHORTCUT = /^shortcut:[^/]+/;
const SHARED_ASSETS = ".assets/";

const folderOf = (path: string) => path.split("/").slice(0, -1).join("/");
const rootOf = (path: string) => SHORTCUT.exec(path)?.[0] ?? "";

export function typstImageSource(targetPath: string): ImageSource {
  return {
    isMarkdown: false,
    async load() {
      const resources = await api.listResources(targetPath);
      return resources
        .filter((resource) => resource.kind === "image")
        .map(({ name, reference, path, scope }) => ({
          name,
          location: reference,
          path,
          section: scope === "project" ? "Project" : "Shared assets",
          choose: async () => reference,
        }));
    },
    build(reference, width, caption) {
      const code = `#image("${reference}"${width ? `, width: ${width}` : ""})`;
      return caption ? typstFigure(code, caption) : code;
    },
  };
}

export function markdownImageSource(target: { path: string; standalone: boolean }, activePath: string): ImageSource {
  const documentPath = target.standalone ? target.path : `${target.path}/${activePath}`;
  const folder = folderOf(documentPath);

  function isLinkable(path: string) {
    if (path.startsWith(SHARED_ASSETS)) return false;
    return target.standalone ? rootOf(path) === rootOf(documentPath) : path.startsWith(`${target.path}/`);
  }

  function sectionOf(path: string) {
    if (path.startsWith(SHARED_ASSETS)) return "Shared assets";
    if (folderOf(path) === folder) return "In this folder";
    if (!target.standalone && isLinkable(path)) return "In this project";
    return "Workspace";
  }

  async function choose(path: string) {
    if (isLinkable(path)) return relativePathTo(documentPath, path);
    const name = await api.copyImageToFolder(path, folder);
    await refreshTarget();
    return name;
  }

  return {
    isMarkdown: true,
    async load() {
      const order = ["In this folder", "In this project", "Workspace", "Shared assets"];
      const images = await api.listWorkspaceImages();
      return images
        .map(({ name, path }) => ({ name, location: path.replace(SHORTCUT, "").replace(/^\//, ""), path, section: sectionOf(path), choose: () => choose(path) }))
        .sort((first, second) => order.indexOf(first.section) - order.indexOf(second.section) || first.location.localeCompare(second.location));
    },
    build: (reference, _width, description) => markdownImage(reference, description || undefined),
    async addFromDevice() {
      const sources = await pickFiles("images");
      if (sources.length === 0) return [];
      const names = await api.importIntoFolder(folder, sources);
      await refreshTarget();
      return names;
    },
  };
}
