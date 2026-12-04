import { nativeModule, type ConfigFileRead } from "@ardia/shell";

export type { ConfigFileRead };

const Config = nativeModule("ArdiaConfig");

export const readConfigFile = (name: string): ConfigFileRead => Config.readFile(name);
const watchConfigFiles = (names: string[]) => Config.watch(names);
const writeConfigSchemas = (files: Record<string, string>) => Config.writeSchemas(files);
export const onConfigChange = (listener: () => void) => Config.addListener("onChange", listener);
