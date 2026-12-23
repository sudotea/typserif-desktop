import * as api from "#lib/ts/api";
import { typstImageSource } from "#lib/ts/editor/image-sources";
import { loadInParallel } from "#lib/ts/load-in-parallel";
import type { GridSyntax } from "./figure-grid";

export interface GridImage {
  key: string;
  name: string;
  choose: () => Promise<string>;
}

export interface GridImageSource {
  load: () => Promise<GridImage[]>;
  loadPreviews: (images: GridImage[], isCurrent: () => boolean, onloaded: (image: GridImage, preview: string) => void) => Promise<void>;
  build: (reference: string) => string;
}

export function gridImageSource(targetPath: string, syntax: GridSyntax): GridImageSource {
  const requested = new Set<string>();

  return {
    async load() {
      const images = await typstImageSource(targetPath).load();
      return images.map(({ path, location, choose }) => ({ key: path, name: location, choose }));
    },
    loadPreviews: (images, isCurrent, onloaded) =>
      loadInParallel(images, isCurrent, async (image) => {
        if (requested.has(image.key)) return;
        requested.add(image.key);
        const preview = await api.thumbnail(image.key);
        if (preview.kind === "image") onloaded(image, preview.data);
      }),
    build: (reference) => (syntax === "latex" ? `\\includegraphics[width=\\linewidth]{${reference}}` : `#image("${reference}", width: 100%)`),
  };
}
