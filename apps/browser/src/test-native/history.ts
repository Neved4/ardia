// Test-only stand-in for platform/history.ts. The engine calls are async no-ops: the list update
// under test happens in the store, not in the engine, so the engine needs no state here.
export async function addHistoryVisits(): Promise<void> {}
export async function deleteHistoryUrls(): Promise<void> {}
export async function queryHistory(): Promise<unknown[]> {
  return [];
}
export async function importHistoryRows(): Promise<number> {
  return 0;
}
export function watchHistory(): () => void {
  return () => {};
}
export function onHistoryChanged(): () => void {
  return () => {};
}
