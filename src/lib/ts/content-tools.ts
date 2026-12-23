import { reviewRequest } from "./review/client";
import { confirmServerHas, type ServerFeature } from "./state.svelte";

const SERVER_TOO_OLD = "Update your Typserif server to use this";

export async function requireServer(feature: ServerFeature) {
  if (!(await confirmServerHas(feature))) throw new Error(SERVER_TOO_OLD);
}

export async function contentToolsRequest<T = void>(method: string, path: string, body?: unknown): Promise<T> {
  await requireServer("content-tools");
  return reviewRequest<T>(method, path, body);
}
