import { contentToolsRequest, requireServer } from "./content-tools";
import { reviewRequest } from "./review/client";

export type ItemKind = "document" | "project" | "folder" | "file";
export type EditableKind = "document" | "project";

export interface CloudItem<Kind = ItemKind> {
  kind: Kind;
  id: string;
  name: string;
}

export interface RenamableItem extends CloudItem<EditableKind> {
  folderId: string | null;
}

export interface ItemPerson {
  id: string;
  name: string;
  email: string | null;
  is_team: boolean;
}

export interface ItemAccess {
  name: string;
  email: string | null;
  role: string;
  source: "owner" | "team" | "shared" | "folder";
  via: string | null;
}

export interface ItemDetails {
  kind: ItemKind;
  name: string;
  owner: ItemPerson;
  your_role: string;
  size_bytes: number;
  location: string[] | null;
  created_at: string;
  updated_at: string | null;
  last_edited_by: ItemPerson | null;
  mime_type: string | null;
  link_access: string | null;
  access: ItemAccess[];
}

const itemPath = ({ kind, id }: CloudItem<EditableKind>) => `/${kind}s/${encodeURIComponent(id)}`;

export async function renameItem(item: RenamableItem, name: string) {
  await requireServer("renames");
  const nameField = item.kind === "document" ? { title: name } : { name };
  await reviewRequest("PATCH", itemPath(item), { folder_id: item.folderId, ...nameField });
}

export const duplicateItem = (item: CloudItem<EditableKind>) => contentToolsRequest("POST", `${itemPath(item)}/duplicate`);

export const fetchItemDetails = ({ kind, id }: CloudItem) =>
  contentToolsRequest<ItemDetails>("GET", `/item-info/${kind}/${encodeURIComponent(id)}`);
