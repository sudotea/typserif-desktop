import * as api from "./api";
import { fromBase64 } from "./base64";

const SHOWN_CHARACTERS = 4000;

export async function cloudMarkdownPreview(fileId: string): Promise<string> {
  const { content } = await api.cloudReadFile(fileId);
  return new TextDecoder().decode(fromBase64(content)).slice(0, SHOWN_CHARACTERS);
}
