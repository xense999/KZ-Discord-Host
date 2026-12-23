import { open } from "@tauri-apps/plugin-dialog";

export async function pickExe(title: string): Promise<string | null> {
  return open({ multiple: false, filters: [{ name: "執行檔", extensions: ["exe"] }], title });
}

export async function pickFolder(title: string): Promise<string | null> {
  return open({ directory: true, title });
}
