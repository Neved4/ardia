import type { ApplyBatch, ScopeState } from "./scopeState.ts";

function failedBatchFingerprint(batch: ApplyBatch) {
  let hash = 2166136261;
  const add = (value: string) => {
    for (let i = 0; i < value.length; i++) hash = Math.imul(hash ^ value.charCodeAt(i), 16777619);
    hash = Math.imul(hash ^ 31, 16777619);
  };
  add(batch.p);
  for (const key of Object.keys(batch.k).sort()) {
    add(key);
    add(batch.k[key]![0] ?? "\0");
    add(batch.k[key]![1] ?? "\0");
  }
  return `${batch.p}:${Object.keys(batch.k).length}:${hash >>> 0}`;
}

function sameFailedBatch(left: ApplyBatch, right: ApplyBatch) {
  if (left.p !== right.p) return false;
  const leftKeys = Object.keys(left.k);
  const rightKeys = Object.keys(right.k);
  return leftKeys.length === rightKeys.length && leftKeys.every((key) => {
    const a = left.k[key]!;
    const b = right.k[key];
    return !!b && a[0] === b[0] && a[1] === b[1];
  });
}

function hasInterveningKeyWrite(kept: (ApplyBatch | null)[], index: number, batch: ApplyBatch) {
  const keys = Object.keys(batch.k);
  for (let i = index + 1; i < kept.length; i++) {
    const between = kept[i];
    if (between && keys.some((key) => key in between.k)) return true;
  }
  return false;
}

export function compactFailedBatches(state: ScopeState) {
  const batches = state.applying;
  if (!batches || batches.length < 2) return 0;
  const kept: (ApplyBatch | null)[] = [];
  const candidates = new Map<string, number[]>();
  let removed = 0;
  for (const batch of batches) {
    if (batch.f !== 1 || batch.ok === 1 || batch.r === 1 || batch.cut?.length) {
      kept.push(batch);
      continue;
    }
    const fingerprint = failedBatchFingerprint(batch);
    const matches = candidates.get(fingerprint) ?? [];
    let duplicate: number | undefined;
    for (let i = matches.length - 1; i >= 0; i--) {
      const index = matches[i]!;
      const previous = kept[index];
      if (previous && sameFailedBatch(previous, batch) && !hasInterveningKeyWrite(kept, index, batch)) {
        duplicate = index;
        break;
      }
    }
    if (duplicate !== undefined) {
      kept[duplicate] = null;
      removed++;
    }
    matches.push(kept.length);
    candidates.set(fingerprint, matches);
    kept.push(batch);
  }
  if (removed) {
    const compacted = kept.filter((batch): batch is ApplyBatch => batch !== null);
    if (compacted.length) state.applying = compacted;
    else delete state.applying;
  }
  return removed;
}
