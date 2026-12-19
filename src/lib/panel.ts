import { writable } from "svelte/store";
import { api } from "./api";
import catalog from "./catalog.json";

export type Group = "system" | "desktop" | "boot" | "dev" | "live";

export interface App {
  id: string;
  package: string;
  name: string;
  group: Group;
  desktop: string | null;
  bootloader: string | null;
  text: Record<string, { summary: string; body: { item: boolean; text: string }[] }>;
  /** The captions of its screenshots, by language: assets/shots/<id>/<n>.jpg */
  shots: Record<string, string>[];
}

export interface System {
  desktop: string;
  bootloader: string;
  live: boolean;
}

export interface Status {
  installed: string;
  candidate: string;
}

export const apps = catalog as App[];

const DESKTOPS: Record<string, string> = { xfce: "Xfce", kde: "Plasma", gnome: "GNOME", sway: "Sway" };
const LOADERS: Record<string, string> = { grub: "GRUB", limine: "Limine", "systemd-boot": "systemd-boot" };

/** The desktop or boot loader an application needs, as people call it. */
export const requirement = (app: App) => (app.desktop ? DESKTOPS[app.desktop] : app.bootloader ? LOADERS[app.bootloader] : "");

/** Why it cannot be installed here: a translation key, or "" when it can. */
export function blocked(app: App, system: System | null, status: Status | undefined): string {
  if (!system || !fits(app, system)) return "panel.onlyFor";
  if (app.group === "live" && !system.live) return "panel.liveOnly";
  return status?.candidate ? "" : "panel.unavailable";
}

/** Whether an application is for this desktop and this boot loader. */
export const fits = (app: App, system: System) =>
  (app.desktop === null || app.desktop === system.desktop) && (app.bootloader === null || app.bootloader === system.bootloader);

export const system = writable<System | null>(null);
export const status = writable<Record<string, Status>>({});

export async function loadSystem(): Promise<void> {
  system.set(await api.invoke<System>("get_system"));
}

export async function loadStatus(): Promise<void> {
  status.set(await api.invoke<Record<string, Status>>("get_status"));
}
