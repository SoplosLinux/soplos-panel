import { get, writable } from "svelte/store";
import { runJobDetailed } from "./job";

// One job at a time, followed by the strip at the bottom of the window. The
// window never runs apt itself: the privileged helper takes a closed list of
// operations (src-tauri/src/commands/privileged.rs).

export type Op = { op: "install"; id: string } | { op: "remove"; id: string } | { op: "refresh" };

export type ApplyPhase = "idle" | "running" | "done" | "failed";

export const applyState = writable<{ phase: ApplyPhase; output: string }>({ phase: "idle", output: "" });

export async function run(op: Op): Promise<void> {
  if (get(applyState).phase === "running") return;
  applyState.set({ phase: "running", output: "" });
  try {
    const status = await runJobDetailed("run_privileged_ops", { ops: [op] }, (output) => applyState.update((s) => ({ ...s, output })));
    applyState.set({ phase: status.success ? "done" : "failed", output: status.output });
  } catch (error) {
    applyState.set({ phase: "failed", output: String(error) });
  }
}

/** Hides the strip of the last job once it has finished. */
export function closeApply(): void {
  if (get(applyState).phase === "running") return;
  applyState.set({ phase: "idle", output: "" });
}
