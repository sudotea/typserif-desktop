import { contentToolsRequest } from "./content-tools";

export type LinkFormat = "pdf" | "slides" | "speaker";

interface FormatStatus {
  enabled: boolean;
  views: number;
  last_viewed_at: string | null;
}

export interface PublicLink {
  id: string;
  slug: string;
  kind: "document" | "project";
  item_id: string;
  item_name: string;
  created_at: string;
  pdf: FormatStatus;
  slides: FormatStatus;
  speaker: FormatStatus;
}

export interface PublicLinkPolicy {
  pdf_enabled: boolean;
  slides_enabled: boolean;
  speaker_enabled: boolean;
  max_links_per_user: number;
}

export interface OwnPublicLinks {
  policy: PublicLinkPolicy;
  links: PublicLink[];
}

export const linkFormats: { format: LinkFormat; label: string; icon: string }[] = [
  { format: "pdf", label: "PDF", icon: "ph:file-pdf" },
  { format: "slides", label: "Slides", icon: "ph:presentation" },
  { format: "speaker", label: "Speaker view", icon: "ph:microphone-stage" },
];

const itemPath = (link: PublicLink) => `/public-links/${link.kind}/${encodeURIComponent(link.item_id)}`;

export const fetchPublicLinks = () => contentToolsRequest<OwnPublicLinks>("GET", "/public-links");

export const removePublicLink = (link: PublicLink) => contentToolsRequest("DELETE", itemPath(link));

export const renamePublicLink = (link: PublicLink, name: string) =>
  contentToolsRequest<PublicLink>("PUT", itemPath(link), {
    slug: name.trim().toLowerCase().replace(/\s+/g, "-"),
    pdf_enabled: link.pdf.enabled,
    slides_enabled: link.slides.enabled,
    speaker_enabled: link.speaker.enabled,
  });

export function linksAllowed(policy: PublicLinkPolicy) {
  return policy.pdf_enabled || policy.slides_enabled || policy.speaker_enabled;
}

export function publicUrl(serverUrl: string, link: PublicLink, format: LinkFormat) {
  const server = serverUrl.replace(/\/+$/, "");
  if (format === "pdf") return `${server}/pdf/${link.slug}`;
  return format === "slides" ? `${server}/slides/${link.slug}` : `${server}/slides/${link.slug}/speaker`;
}

export function lastOpened(link: PublicLink): string | null {
  return linkFormats
    .map(({ format }) => link[format].last_viewed_at)
    .filter((value) => value !== null)
    .sort()
    .at(-1) ?? null;
}
