import { invoke, isTauri } from "@tauri-apps/api/core";

export type AppInfo = {
  name: string;
  version: string;
  platform: string;
  stage: string;
};

export async function readAppInfo(): Promise<AppInfo | null> {
  if (!isTauri()) return null;
  return invoke<AppInfo>("get_app_info");
}

export async function readRuntimeStatus(): Promise<string> {
  if (!isTauri()) return "Browser preview: desktop bridge is available after launching through Tauri.";
  return invoke<string>("get_runtime_status");
}
