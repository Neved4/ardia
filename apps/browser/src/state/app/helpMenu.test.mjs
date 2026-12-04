import assert from "node:assert/strict";
import { test } from "node:test";
const { helpMenuItems } = await import("./helpMenu.ts");

test("the shared Help menu includes Copy Diagnostics and leaves Copy Last Freeze out", () => {
  const listed = (command) => ({ id: command, title: command });
  const items = helpMenuItems(listed);

  assert.deepEqual(
    items.map((item) => "id" in item ? item.id : null),
    ["keyboardShortcuts", "releaseNotes", "copyDiagnostics", "checkForUpdates", "reportProblem"],
  );
});
