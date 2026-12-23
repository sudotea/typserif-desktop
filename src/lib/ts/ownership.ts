import { contentToolsRequest } from "./content-tools";
import type { ShareItem, ShareKind } from "./sharing";
import { confirmServerHas } from "./state.svelte";

export interface OwnershipTransfer {
  id: string;
  item_kind: ShareKind;
  item_id: string;
  item_name: string | null;
  from_user_id: string;
  from_username: string;
  to_user_id: string;
  to_username: string;
  created_at: string;
}

const transferPath = (transferId: string) => `/transfers/${encodeURIComponent(transferId)}`;

export async function fetchIncomingTransfers(): Promise<OwnershipTransfer[]> {
  if (!(await confirmServerHas("content-tools"))) return [];
  const transfers = await contentToolsRequest<{ incoming: OwnershipTransfer[] }>("GET", "/transfers").catch(() => null);
  return transfers?.incoming ?? [];
}

export const requestTransfer = (item: ShareItem, toUserId: string) =>
  contentToolsRequest<OwnershipTransfer>("POST", "/transfers", { item_kind: item.kind, item_id: item.id, to_user_id: toUserId });

export const acceptTransfer = (transferId: string) => contentToolsRequest("POST", `${transferPath(transferId)}/accept`);

export const cancelTransfer = (transferId: string) => contentToolsRequest("DELETE", transferPath(transferId));
