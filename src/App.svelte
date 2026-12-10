<script lang="ts">
  import { setContext, onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { getVersion } from "@tauri-apps/api/app";
  import { _, locale } from "svelte-i18n";
  import { LayoutGrid, Settings2, Palette, Power, Code2, Disc3, RefreshCw, Search } from "lucide-svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import AboutDialog from "./components/AboutDialog.svelte";
  import DialogHost from "./components/DialogHost.svelte";
  import Hero from "./components/Hero.svelte";
  import JobBar from "./components/JobBar.svelte";
  import AppCard from "./components/AppCard.svelte";
  import AppSheet from "./components/AppSheet.svelte";
  import WindowControls from "./components/WindowControls.svelte";
  import { frameless, maximized } from "./lib/window";
  import { apps, system, loadSystem, loadStatus, type App } from "./lib/panel";
  import { run, applyState } from "./lib/pending";

  const icons = { all: LayoutGrid, system: Settings2, desktop: Palette, boot: Power, dev: Code2, live: Disc3 };

  $: tabs = Object.entries(icons).map(([id, icon]) => ({
    id,
    icon,
    label: $_(`app.tabs.${id}.label`),
    title: $_(`app.tabs.${id}.title`),
    description: $_(`app.tabs.${id}.description`),
  }));

  let active = "all";
  let query = "";
  let appVersion = "";
  let aboutOpen = false;
  let selected: App | null = null;

  onMount(async () => {
    appVersion = await getVersion().catch(() => "");
    await loadSystem().catch(() => system.set({ desktop: "other", bootloader: "grub", live: false }));
    await loadStatus().catch(() => undefined);
  });

  // The whole catalog is shown: what does not fit this system cannot be
  // installed here, but it is still presented.
  $: language = ($locale ?? "en").slice(0, 2);
  $: needle = query.trim().toLowerCase();
  $: shown = apps.filter(
    (app) => (active === "all" || app.group === active) && (!needle || `${app.name} ${app.text[language]?.summary} ${app.text[language]?.body.map((b) => b.text).join(" ")}`.toLowerCase().includes(needle)),
  );

  async function refresh() {
    await run({ op: "refresh" });
    await loadStatus();
  }

  function select(id: string) {
    active = id;
    document.getElementById("main-scroll")?.scrollTo({ top: 0 });
  }

  setContext("navigate", select);
  setContext("openAbout", () => (aboutOpen = true));

  $: activeTab = tabs.find((t) => t.id === active)!;

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "F1") {
      e.preventDefault();
      aboutOpen = true;
      return;
    }
    if (!e.ctrlKey) return;
    if (e.key === "q" || e.key === "Q") {
      e.preventDefault();
      getCurrentWindow().close();
    } else if (e.code === "Tab") {
      e.preventDefault();
      const dir = e.shiftKey ? -1 : 1;
      const idx = tabs.findIndex((t) => t.id === active);
      select(tabs[(idx + dir + tabs.length) % tabs.length].id);
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="relative h-screen bg-dark {$frameless && !$maximized ? 'window-card' : ''}">
{#if $frameless}
  <div class="absolute right-2 top-[5px] z-40"><WindowControls /></div>
{/if}
<div class="flex h-full overflow-hidden">
  <Sidebar {tabs} {active} onSelect={select} {appVersion} />

  <div class="flex-1 flex flex-col overflow-hidden min-w-0">
    <Hero title={activeTab.title} description={activeTab.description} icon={activeTab.icon}>
      <button
        class="flex items-center gap-1.5 rounded-md border border-white/25 bg-black/45 px-[9px] py-1 text-[0.78rem] text-white hover:bg-black/60 disabled:opacity-50"
        disabled={$applyState.phase === "running"}
        on:click={refresh}
      >
        <RefreshCw size={13} />
        {$_("panel.refresh")}
      </button>
    </Hero>
    <div id="main-scroll" class="content-scroll flex-1 overflow-y-auto p-7">
      <label class="mb-4 flex items-center gap-2 rounded-lg border border-border bg-surface-2 px-3 py-2">
        <Search size={15} class="shrink-0 text-text-muted" />
        <input class="min-w-0 flex-1 bg-transparent text-[0.85rem] text-text-bright outline-none" placeholder={$_("panel.search")} bind:value={query} />
      </label>
      {#if shown.length === 0}
        <p class="text-[0.82rem] text-text-muted">{$_("panel.nothing")}</p>
      {:else}
        <div class="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-4">
          {#each shown as app (app.id)}
            <AppCard {app} on:open={(e) => (selected = e.detail)} />
          {/each}
        </div>
      {/if}
    </div>
    <JobBar />
    <div class="h-1.5 bg-surface-2 shrink-0 overflow-hidden">
      {#if $applyState.phase === "running"}
        <div class="h-full w-1/3 bg-primary progress-slide"></div>
      {/if}
    </div>
  </div>
</div>

{#if selected}
  <AppSheet app={selected} onClose={() => (selected = null)} />
{/if}

{#if aboutOpen}
  <AboutDialog onClose={() => (aboutOpen = false)} />
{/if}

<DialogHost />
</div>
