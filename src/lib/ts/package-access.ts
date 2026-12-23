import { contentToolsRequest } from "./content-tools";
import type { ServerPackage } from "./server-packages";
import { app } from "./state.svelte";

export type PackageVisibility = "public" | "private";

export interface PackageAccess {
  visibility: PackageVisibility;
  users: { id: string; username: string; email: string | null }[];
  teams: { id: string; name: string }[];
}

const accessPath = (packageId: string) => `/packages/${encodeURIComponent(packageId)}/access`;

export const fetchPackageAccess = (packageId: string) => contentToolsRequest<PackageAccess>("GET", accessPath(packageId));

export const setPackageVisibility = (packageId: string, visibility: PackageVisibility) =>
  contentToolsRequest<PackageAccess>("PUT", `${accessPath(packageId)}/visibility`, { visibility });

export const addPackageUser = (packageId: string, email: string) =>
  contentToolsRequest<PackageAccess>("POST", `${accessPath(packageId)}/users`, { email });

export const removePackageUser = (packageId: string, userId: string) =>
  contentToolsRequest<PackageAccess>("DELETE", `${accessPath(packageId)}/users/${encodeURIComponent(userId)}`);

export const addPackageTeam = (packageId: string, teamId: string) =>
  contentToolsRequest<PackageAccess>("POST", `${accessPath(packageId)}/teams`, { team_id: teamId });

export const removePackageTeam = (packageId: string, teamId: string) =>
  contentToolsRequest<PackageAccess>("DELETE", `${accessPath(packageId)}/teams/${encodeURIComponent(teamId)}`);

export function canManagePackage(pack: ServerPackage) {
  if (!app.account || !pack.owner_id) return false;
  if (pack.owner_id === app.account.user_id) return true;
  return app.cloudSpaces.some((space) => space.id === pack.owner_id && space.role !== "viewer");
}
