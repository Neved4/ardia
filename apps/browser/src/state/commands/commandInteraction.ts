import type { BrowserCommand } from "../../platform/commands";

type CommandInteraction = "quiet" | "interactive" | "asksWhen";

export const KEY_REPEAT_IGNORED_COMMANDS: ReadonlySet<string> = new Set(["focusCommandBar"]);
