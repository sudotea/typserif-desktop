import * as api from "./api";
import { resolveRelativePath } from "./editor/markdown-preview";
import { app } from "./state.svelte";
import { smallPicture } from "./thumbnail-image";

export type CardImageLoader = (href: string) => Promise<string | null>;

export function localCardImages(markdownPath: string): CardImageLoader {
  return async (href) => {
    const path = resolveRelativePath(markdownPath, href);
    if (path === null || !api.isImagePath(path)) return null;
    return smallPicture((await api.readImage(path)).data);
  };
}

function cloudFolderPath(folderId: string | null): string[] {
  const names: string[] = [];
  let next = folderId;
  while (next) {
    const folder = app.cloudFolderTree.find((candidate) => candidate.id === next);
    if (!folder) break;
    names.unshift(folder.name);
    next = folder.parent_id;
  }
  return names;
}

function findCloudFolder(names: string[]): string | null | undefined {
  let parentId: string | null = null;
  for (const name of names) {
    const folder: api.CloudFolder | undefined = app.cloudFolderTree.find((candidate) => candidate.parent_id === parentId && candidate.name === name);
    if (!folder) return undefined;
    parentId = folder.id;
  }
  return parentId;
}

export function cloudCardImages(file: { name: string; folder_id: string | null }): CardImageLoader {
  return async (href) => {
    const path = resolveRelativePath([...cloudFolderPath(file.folder_id), file.name].join("/"), href);
    if (path === null || !api.isImagePath(path)) return null;
    const names = path.split("/");
    const imageName = names.pop();
    const folderId = findCloudFolder(names);
    if (folderId === undefined) return null;
    const files = await api.cloudListFiles(folderId);
    const image = files.find((candidate) => candidate.name === imageName);
    return image ? smallPicture(await api.cloudImageData(image.id)) : null;
  };
}
