import { systemInfo } from "../../platform/app";
import { openUrls } from "../browser/actions";

function releaseNotesUrl(version = systemInfo().appVersion): string | null {
  const page = systemInfo().releaseNotesURL;
  if (!page || !/^https?:\/\//i.test(page)) return null;
  return version ? `${page}#${version}` : page;
}

export function openReleaseNotesPage(windowId?: string | null) {
  const url = releaseNotesUrl();
  if (url) openUrls([url], windowId);
}

