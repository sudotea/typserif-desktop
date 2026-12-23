import { contentToolsRequest } from "../content-tools";
import { reviewRequest } from "../review/client";
import { app } from "../state.svelte";

export interface OwnTemplate {
  id: string;
  title: string;
}

const OWN_TEMPLATE_PREFIX = "drawing:";

const templatePath = (drawingId: string) => `/drawings/${encodeURIComponent(drawingId)}/template`;

export const ownTemplateKey = (drawingId: string) => `${OWN_TEMPLATE_PREFIX}${drawingId}`;

export function ownTemplateId(template: string): string | null {
  return template.startsWith(OWN_TEMPLATE_PREFIX) ? template.slice(OWN_TEMPLATE_PREFIX.length) : null;
}

export async function fetchOwnTemplates(): Promise<OwnTemplate[]> {
  if (!app.account) return [];
  const templates = await reviewRequest<OwnTemplate[]>("GET", "/drawings/templates").catch(() => []);
  return Array.isArray(templates) ? templates : [];
}

export async function templateScene(drawingId: string): Promise<string> {
  return JSON.stringify(await reviewRequest<unknown>("GET", `/drawings/${encodeURIComponent(drawingId)}/scene`));
}

export const isDrawingTemplate = (drawingId: string) => contentToolsRequest<boolean>("GET", templatePath(drawingId));

export const setDrawingTemplate = (drawingId: string, enabled: boolean) =>
  contentToolsRequest(enabled ? "PUT" : "DELETE", templatePath(drawingId));
