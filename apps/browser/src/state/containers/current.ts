import { useBrowser } from "../browser/store";
import { useShallow } from "zustand/react/shallow";
import { canDeleteContainer } from "./containers";

export function websiteContainersForMenu() {
  const s = useBrowser.getState();
  return Object.values(s.containers).map((container) => ({ container, canDelete: canDeleteContainer(s, container.id) }));
}

export function websiteContainer(id: string) {
  return useBrowser.getState().containers[id];
}

export function useWebsiteContainers() {
  return useBrowser(useShallow((s) => Object.values(s.containers).map((container) => ({
    container,
    canDelete: canDeleteContainer(s, container.id),
  }))));
}
