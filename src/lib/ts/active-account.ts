import { app } from "./state.svelte";

export function activeAccountKey(): string {
  if (!app.account) return "";
  const server = (app.settings?.server_url ?? "").replace(/\/+$/, "");
  return `${server}#${app.account.email.toLowerCase()}`;
}
