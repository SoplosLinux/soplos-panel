<script lang="ts">
  import { _, locale } from "svelte-i18n";
  import { createEventDispatcher } from "svelte";
  import { requirement, status, type App } from "../lib/panel";
  import AppActions from "./AppActions.svelte";

  // A card of the catalog. All of them are the same size, whatever they say.
  export let app: App;

  const open = createEventDispatcher<{ open: App }>();
  $: text = app.text[($locale ?? "en").slice(0, 2)] ?? app.text.en;
  $: installed = !!$status[app.package]?.installed;
</script>

<article class="relative flex h-[260px] flex-col items-center gap-2 rounded-xl border border-border bg-surface p-4 text-center transition-colors hover:border-primary">
  <!-- Covers the card, under the buttons: the whole card opens the sheet. -->
  <button class="absolute inset-0 rounded-xl focus-visible:ring-2 focus-visible:ring-primary/60" aria-label={app.name} on:click={() => open("open", app)}></button>
  {#if installed}
    <span class="absolute right-2 top-2 rounded-full bg-primary/15 px-2 py-0.5 text-[0.64rem] text-primary">{$_("panel.installedShort")}</span>
  {:else if requirement(app)}
    <span class="absolute right-2 top-2 rounded-full bg-surface-2 px-2 py-0.5 text-[0.64rem] text-text-muted">{requirement(app)}</span>
  {/if}
  <img src="/assets/apps/{app.id}.png" alt="" class="pointer-events-none mt-2 h-[80px] w-[80px] shrink-0 object-contain" />
  <h2 class="pointer-events-none w-full truncate text-[0.92rem] font-semibold text-text-bright">{app.name}</h2>
  <p class="pointer-events-none line-clamp-3 text-[0.74rem] leading-snug text-text-muted">{text.summary}</p>
  <div class="relative mt-auto"><AppActions {app} /></div>
</article>
