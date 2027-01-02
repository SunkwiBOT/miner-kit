import { timePreferences } from "../time/time.svelte";
import { zoneWallMs } from "../time/time.utils";
import { REVOKE_DOWNLOAD_URL_MS } from "./api.constants";

// ! The day is the one the dashboard shows, as in the names the desktop app gives its save dialogs
// (`desktop::export_file`).
export const datedFileName = (name: string, extension: string, now = Date.now()): string =>
  `${name}-${new Date(zoneWallMs(now, timePreferences.zone)).toISOString().slice(0, 10)}.${extension}`;

export const downloadFile = (content: string, type: string, filename: string): void => {
  const blob = new Blob([content], { type });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");

  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  // ! Revoked on a timer, not right after `click()`: an immediate revoke
  // cancels the download on iOS Safari and some Firefox versions
  // (https://bugs.webkit.org/show_bug.cgi?id=211234).
  setTimeout(() => URL.revokeObjectURL(url), REVOKE_DOWNLOAD_URL_MS);
};
