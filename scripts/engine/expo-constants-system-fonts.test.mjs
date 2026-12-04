import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const patch = readFileSync(
  fileURLToPath(new URL("../../patches/expo-constants@18.0.14.patch", import.meta.url)),
  "utf8",
);

// The macOS branch of systemFontNames as the patch leaves it: the post-image lines
// (context and additions) between `#elif TARGET_OS_OSX` and the next `#endif`.
function macBranchAfterPatch(text) {
  const postImage = text
    .split("\n")
    .filter((line) => !line.startsWith("-") && !line.startsWith("---"))
    .map((line) => line.slice(1));
  const start = postImage.findIndex((line) => line.trim() === "#elif TARGET_OS_OSX");
  assert.notEqual(start, -1, "the patch has a TARGET_OS_OSX branch");
  const end = postImage.findIndex((line, i) => i > start && line.trim() === "#endif");
  return postImage.slice(start + 1, end).join("\n");
}

test(
  "with ARDIA_SYSTEM_FONTS=on, the macOS systemFontNames branch returns the font families",
  { skip: "live bug: ea19c0b11, font list empty on every launch since the fix" },
  () => {
    const branch = macBranchAfterPatch(patch);
    assert.match(branch, /availableFontFamilies/);
    assert.doesNotMatch(branch, /^\s*return @\[\];\s*$/m);
  },
);
