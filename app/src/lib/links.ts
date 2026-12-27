// Web links: opened in the user's browser (a new tab in the browser preview).

import { inTauri } from "./api";

/** Tributary on GitHub. */
export const REPO_URL = "https://github.com/shivarya/tributary";

/** The project this app is a fork of (MIT). */
export const UPSTREAM_URL = "https://github.com/FortoGraphy/prism-download-manager";

/** Whether the browser extension can be had from the browsers' stores. Until then it is added by hand. */
export const IN_STORES: boolean = false;

export async function openUrl(url: string) {
  if (inTauri) {
    const opener = await import("@tauri-apps/plugin-opener");
    await opener.openUrl(url);
  } else {
    window.open(url, "_blank", "noopener");
  }
}
