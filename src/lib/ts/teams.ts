import * as api from "./api";
import { openCloudSpace, showSpace } from "./cloud-spaces";
import { reviewRequest } from "./review/client";
import { app } from "./state.svelte";

export type TeamRole = "owner" | "admin" | "member" | "viewer";
export type AssignableRole = Exclude<TeamRole, "owner">;
export type DefaultRole = "member" | "viewer";

export interface TeamSummary {
  id: string;
  name: string;
  description: string | null;
  icon: string | null;
  color: string | null;
  default_role: DefaultRole | null;
  namespace: string | null;
  role: TeamRole;
  member_count: number;
  created_at: string;
}

export interface TeamMember {
  user_id: string;
  username: string;
  email: string;
  role: TeamRole;
  created_at: string;
}

export interface TeamOverview {
  usage: { total_size_bytes: number };
  quota_bytes: number;
  documents: number;
  projects: number;
  files: number;
  packages: number;
}

export interface TeamDetail extends TeamSummary {
  members: TeamMember[];
  max_members: number;
  overview: TeamOverview;
}

export interface TeamChanges {
  name?: string;
  description?: string;
  icon?: string;
  color?: string;
  default_role?: DefaultRole;
  namespace?: string;
}

export const roleLabels: Record<TeamRole, string> = { owner: "Owner", admin: "Admin", member: "Member", viewer: "Viewer" };

export const roleDescriptions: Record<AssignableRole, string> = {
  admin: "Can manage members and all content",
  member: "Can create, edit and delete projects and documents",
  viewer: "Can open content but not change it",
};

const teamPath = (teamId: string) => `/teams/${encodeURIComponent(teamId)}`;
const memberPath = (teamId: string, userId: string) => `${teamPath(teamId)}/members/${encodeURIComponent(userId)}`;

export const fetchTeam = (teamId: string) => reviewRequest<TeamDetail>("GET", teamPath(teamId));
export const updateTeam = (teamId: string, changes: TeamChanges) => reviewRequest<TeamSummary>("PATCH", teamPath(teamId), changes);
export const deleteTeam = (teamId: string) => reviewRequest<void>("DELETE", teamPath(teamId));
export const addTeamMember = (teamId: string, email: string, role: AssignableRole) =>
  reviewRequest<TeamMember[]>("POST", `${teamPath(teamId)}/members`, { email, role });
export const changeTeamRole = (teamId: string, userId: string, role: AssignableRole) =>
  reviewRequest<TeamMember[]>("PATCH", memberPath(teamId, userId), { role });
export const removeTeamMember = (teamId: string, userId: string) => reviewRequest<void>("DELETE", memberPath(teamId, userId));
export const transferTeam = (teamId: string, userId: string) => reviewRequest<TeamMember[]>("POST", `${memberPath(teamId, userId)}/transfer`);

export const canManageTeam = (role: TeamRole) => role === "owner" || role === "admin";

export async function reloadTeamList() {
  app.cloudSpaces = await api.cloudListSpaces().catch(() => app.cloudSpaces);
}

export async function createTeam(name: string) {
  const team = await reviewRequest<TeamSummary>("POST", "/teams", { name });
  await reloadTeamList();
  await openCloudSpace(team.id);
}

export async function forgetTeam(teamId: string) {
  app.cloudSpaces = app.cloudSpaces.filter((space) => space.id !== teamId);
  if (app.cloudSpace === teamId) await showSpace(null);
}
