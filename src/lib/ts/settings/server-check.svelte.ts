import * as api from "#lib/ts/api";
import type { CompatibilityStatus } from "#lib/ts/api";

const CHECK_DELAY_MS = 600;

export class ServerCheck {
  status = $state<CompatibilityStatus | null>(null);
  checking = $state(false);
  private timer: ReturnType<typeof setTimeout> | undefined;

  check(address: string) {
    clearTimeout(this.timer);
    if (!address) {
      this.status = null;
      return;
    }
    this.timer = setTimeout(async () => {
      this.status = null;
      this.checking = true;
      this.status = await api.cloudCheckCompatibility(address).catch(() => null);
      this.checking = false;
    }, CHECK_DELAY_MS);
  }

  stop() {
    clearTimeout(this.timer);
  }

  versionFor(address: string) {
    if (!address) return "No server set";
    if (!this.status) return "Checking...";
    return this.status.server_version === "unknown" ? "Unavailable" : this.status.server_version;
  }
}
