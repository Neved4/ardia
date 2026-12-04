import type { WindowsNative } from "@ardia/shell";
import { requireNativeModule, requireOptionalNativeModule } from "expo-modules-core";
import { DEV_EVAL_RESULT, watchDevEval } from "../lib/devEval";

const NATIVE_API_VERSION = 101;

const app = requireOptionalNativeModule<{ apiVersion?: unknown; windowsApiVersion?: unknown }>("ArdiaApp");
const version = (value: unknown) => (typeof value === "number" ? value : 0);
const WINDOWS_NATIVE_API_VERSION = 25;
const onWindows = typeof app?.windowsApiVersion === "number";
const needed = onWindows ? WINDOWS_NATIVE_API_VERSION : NATIVE_API_VERSION;
const built = version(onWindows ? app?.windowsApiVersion : app?.apiVersion);
export const macNativeApiAtLeast = (wanted: number) => !onWindows && built >= wanted;

type Windows = Pick<WindowsNative, "openWindow" | "closeWindow"> & Partial<Pick<WindowsNative, "addListener">>;
type Documents = { readDocument(name: string): string | null; writeDocument(name: string, contents: string): void };

const skewedModule = <Module,>(name: string) => requireOptionalNativeModule<Module>(name) ?? requireNativeModule<Module>("ArdiaShell");

