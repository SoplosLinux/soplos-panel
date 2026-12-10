<script lang="ts">
  import { _ } from "svelte-i18n";
  import { Download, Play, Trash2, RefreshCw } from "lucide-svelte";
  import { api } from "../lib/api";
  import { askConfirm, showError } from "../lib/dialogs";
  import { run, applyState } from "../lib/pending";
  import { blocked, requirement, loadStatus, system, status, type App } from "../lib/panel";

  // The buttons of an application, the same on its card and on its sheet. The
  // card only has room for the first one.
  export let app: App;
  export let full = false;

  $: info = $status[app.package];
  $: installed = !!info?.installed;
  $: reason = blocked(app, $system, info);
  $: update = installed && !reason && info?.installed !== info?.candidate;
  $: busy = $applyState.phase === "running";

  async function install() {
    await run({ op: "install", id: app.id });
    await loadStatus();
  }

  async function remove() {
    if (!(await askConfirm($_("panel.removeTitle", { values: { name: app.name } }), $_("panel.removeBody"), $_("panel.remove"), true))) return;
    await run({ op: "remove", id: app.id });
    await loadStatus();
  }

  async function openApp() {
    try {
      await api.invoke("open_app", { id: app.id });
    } catch (error) {
      void showError($_("common.error"), String(error));
    }
  }

  const button = "flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-lg text-[0.78rem] font-semibold disabled:opacity-40 disabled:cursor-not-allowed";
</script>

<div class="flex flex-wrap items-center gap-2 {full ? 'justify-end' : 'justify-center'}">
  {#if full && reason && !installed}
    <p class="mr-auto text-[0.76rem] text-text-muted">{$_(reason, { values: { name: requirement(app) } })}</p>
  {/if}
  {#if installed}
    {#if update}
      <button class="{button} border border-primary text-primary" disabled={busy} on:click|stopPropagation={install}><RefreshCw size={13} />{$_("panel.update")}</button>
    {/if}
    {#if full}
      <button class="{button} border border-border text-text hover:bg-surface-2" disabled={busy} on:click|stopPropagation={remove}><Trash2 size={13} />{$_("panel.remove")}</button>
    {/if}
    {#if full || !update}
      <button class="{button} bg-surface-2 border border-border text-text-bright hover:border-primary" on:click|stopPropagation={openApp}><Play size={13} />{$_("panel.open")}</button>
    {/if}
  {:else}
    <button class="{button} bg-primary hover:bg-primary-hover text-text-bright" disabled={busy || !!reason} title={reason ? $_(reason, { values: { name: requirement(app) } }) : ""} on:click|stopPropagation={install}><Download size={13} />{$_("panel.install")}</button>
  {/if}
</div>
