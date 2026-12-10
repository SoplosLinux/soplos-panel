<script lang="ts">
  import { _, locale } from "svelte-i18n";
  import { fade, scale } from "svelte/transition";
  import { ChevronLeft, ChevronRight, X } from "lucide-svelte";
  import { autofocus } from "../lib/autofocus";
  import { dialog } from "../lib/dialogs";
  import { status, type App } from "../lib/panel";
  import AppActions from "./AppActions.svelte";

  // Everything about one application: its screenshots and what it is for.
  export let app: App;
  export let onClose: () => void;

  let shot = 0;

  $: language = ($locale ?? "en").slice(0, 2);
  $: text = app.text[language] ?? app.text.en;
  $: info = $status[app.package];
  $: caption = app.shots[shot]?.[language] || app.shots[shot]?.en || "";
  const move = (step: number) => (shot = (shot + step + app.shots.length) % app.shots.length);

  function onKeydown(e: KeyboardEvent) {
    // A dialog asked from the sheet takes the keys while it is open.
    if ($dialog) return;
    if (e.key === "Escape") onClose();
    else if (e.key === "ArrowLeft" && app.shots.length > 1) move(-1);
    else if (e.key === "ArrowRight" && app.shots.length > 1) move(1);
  }

  const arrow = "absolute top-1/2 -translate-y-1/2 rounded-full bg-black/60 p-1.5 text-white hover:bg-black/80";
</script>

<svelte:window on:keydown={onKeydown} />

<div class="fixed inset-0 z-50 flex items-center justify-center p-5" transition:fade|global={{ duration: 120 }}>
  <button class="absolute inset-0 bg-black/70" aria-label={$_("common.close")} tabindex="-1" on:click={onClose}></button>
  <div class="relative flex max-h-full w-full max-w-[820px] flex-col overflow-hidden rounded-xl border border-border bg-surface shadow-2xl" role="dialog" aria-modal="true" aria-label={app.name} transition:scale|global={{ duration: 140, start: 0.96 }}>
    <header class="flex shrink-0 items-center gap-3 border-b border-border px-5 py-3.5">
      <img src="/assets/apps/{app.id}.png" alt="" class="h-12 w-12 shrink-0 object-contain" />
      <div class="min-w-0 flex-1">
        <h2 class="truncate text-[1.1rem] font-bold text-text-bright">{app.name}</h2>
        <p class="text-[0.76rem] text-text-muted">{info?.installed ? $_("panel.installed", { values: { version: info.installed } }) : text.summary}</p>
      </div>
      <button class="shrink-0 rounded p-1.5 text-text-muted hover:bg-surface-2 hover:text-text-bright" title={$_("common.close")} aria-label={$_("common.close")} use:autofocus on:click={onClose}><X size={18} /></button>
    </header>

    <div class="content-scroll min-h-0 flex-1 overflow-y-auto px-5 py-4">
      {#if app.shots.length > 0}
        <div class="relative flex h-[380px] max-h-[48vh] items-center justify-center rounded-lg bg-dark">
          <img src="/assets/shots/{app.id}/{shot + 1}.jpg" alt={caption} class="max-h-full max-w-full object-contain" />
          {#if app.shots.length > 1}
            <button class="{arrow} left-2" aria-label={$_("panel.previous")} on:click={() => move(-1)}><ChevronLeft size={20} /></button>
            <button class="{arrow} right-2" aria-label={$_("panel.next")} on:click={() => move(1)}><ChevronRight size={20} /></button>
          {/if}
        </div>
        <p class="mt-2 text-center text-[0.74rem] text-text-muted">{caption} <span class="whitespace-nowrap">{shot + 1}/{app.shots.length}</span></p>
        {#if app.shots.length > 1}
          <div class="content-scroll mt-2 flex gap-2 overflow-x-auto pb-1">
            {#each app.shots as _shot, index}
              <button class="shrink-0 overflow-hidden rounded border-2 {index === shot ? 'border-primary' : 'border-transparent opacity-60 hover:opacity-100'}" aria-label={String(index + 1)} on:click={() => (shot = index)}>
                <img src="/assets/shots/{app.id}/{index + 1}.jpg" alt="" class="h-12 w-[68px] object-cover" />
              </button>
            {/each}
          </div>
        {/if}
      {:else}
        <p class="rounded-lg bg-dark py-10 text-center text-[0.8rem] text-text-muted">{$_("panel.noShots")}</p>
      {/if}

      <div class="mt-4 flex flex-col gap-2 text-[0.84rem] leading-relaxed text-text">
        {#each text.body as block}
          {#if block.item}
            <p class="flex gap-2"><span class="text-primary">•</span><span>{block.text}</span></p>
          {:else}
            <p>{block.text}</p>
          {/if}
        {/each}
      </div>
    </div>

    <footer class="shrink-0 border-t border-border bg-surface-2/50 px-5 py-3">
      <AppActions {app} full />
    </footer>
  </div>
</div>
