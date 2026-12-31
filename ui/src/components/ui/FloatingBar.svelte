<script lang="ts" generics="T extends string">
  import { type Snippet, untrack } from "svelte";

  import { cn } from "$lib/utils";
  import { holdBottom } from "../../lib/state/overlay.svelte";
  import { BarPhase, EXIT_MS, SWAP_MS } from "./floating-bar.constants";
  import { followSize, lift, turnLight } from "./floating-bar.utils";
  import { scrollParent } from "./virtual-list.utils";

  // ! The bar that floats at the bottom of its page, centred, as large as what it holds: the unsaved
  // changes', a selection's. `view` names what it says: another one fades in its place and the bar
  // takes its size, its bottom still. `alone`: one word, without the actions. `asked`: how many times
  // the user tried to leave, its light turning again at each. Always rendered, it opens and leaves by
  // its phase.
  type FloatingBarPropsType = {
    phase: BarPhase;
    asked: number;
    view: T;
    alone: boolean;
    // ! Narrow, the actions go under the words, each as wide as the bar.
    stacked: boolean;
    say: Snippet<[T]>;
    actions: Snippet;
    role?: "toolbar";
    "aria-label"?: string;
    [data: `data-${string}`]: boolean | string;
  };

  let { phase, asked, view, alone, stacked, say, actions, ...rest }: FloatingBarPropsType =
    $props();

  type ShownType = { view: T; alone: boolean; first: boolean };

  let shown = $state.raw<ShownType | null>(null);
  const open = $derived(phase !== BarPhase.CLOSED);
  const fading = $derived(open && shown !== null && shown.view !== view);

  $effect.pre(() => {
    if (open && untrack(() => shown) === null) {
      shown = { view, alone, first: true };
    }
  });

  $effect(() => {
    if (open ? !fading : shown === null) {
      return;
    }

    const timer = setTimeout(
      () => {
        shown = open ? { view, alone, first: false } : null;
      },
      open ? SWAP_MS : EXIT_MS,
    );

    return () => clearTimeout(timer);
  });

  let wrapper = $state<HTMLElement | null>(null);
  let bar = $state<HTMLElement | null>(null);
  let content = $state<HTMLElement | null>(null);
  let frame = $state<HTMLElement | null>(null);

  // ! The room it takes at the page's end: never less while it shows, whatever its size, and kept once
  // it has left until nobody looks at it. The page behind it never moves.
  let room = $state(0);

  $effect(() => (wrapper && content ? holdBottom(wrapper, content) : undefined));

  $effect(() => {
    if (bar && content) {
      return followSize(bar, content, (height) => {
        room = Math.max(room, height);
      });
    }
  });

  $effect(() => {
    if (shown !== null || !wrapper || room === 0) {
      return;
    }

    const scroller = scrollParent(wrapper) ?? document.documentElement;

    const release = (): void => {
      if (scroller.scrollTop <= Math.max(0, scroller.scrollHeight - room - scroller.clientHeight)) {
        room = 0;
      }
    };

    release();
    scroller.addEventListener("scroll", release, { passive: true });

    return () => scroller.removeEventListener("scroll", release);
  });

  const saving = $derived(phase === BarPhase.SAVING);

  $effect(() => {
    if (frame && open && !untrack(() => saving) && untrack(() => asked) === 0) {
      return turnLight(frame, "OPEN");
    }
  });

  $effect(() => {
    if (frame && saving) {
      return turnLight(frame, "SAVING");
    }
  });

  $effect(() => {
    if (frame && bar && asked > 0) {
      lift(bar);

      return turnLight(frame, "ASKED");
    }
  });
</script>

{#if shown || room > 0}
  <div
    bind:this={wrapper}
    class="@container pointer-events-none sticky bottom-0 z-10 mt-auto flex items-end justify-center"
    style:min-height="{room}px"
  >
    {#if shown}
      {@const current = shown}
      <div
        bind:this={bar}
        {...rest}
        data-floating-bar
        data-phase={phase}
        class="relative flex max-w-full items-end justify-center"
      >
        <span bind:this={frame} data-bar="frame" aria-hidden="true">
          <span data-bar="glow" data-glow="rest"></span>
          <span data-bar="glow" data-glow="strong"></span>
          <span data-bar="glow" data-glow="saved"></span>
          <span data-bar="glow" data-glow="failed"></span>
          <span data-bar="light"><span></span></span>
          <span data-bar="edge">
            <span data-bar="line"></span>
            <span data-bar="light"><span></span></span>
          </span>
          <span data-bar="face"></span>
        </span>
        <div
          bind:this={content}
          class={cn(
            "pointer-events-auto flex max-w-full gap-3 p-3",
            current.alone && "px-5",
            stacked
              ? "flex-col @min-[40rem]:flex-row @min-[40rem]:items-center @min-[40rem]:gap-8 @min-[40rem]:ps-5"
              : "flex-wrap items-center",
            stacked && !current.alone && "w-[100cqw] @min-[40rem]:w-auto",
          )}
        >
          {#key current.view}
            <div
              data-bar="words"
              data-alone={current.alone || undefined}
              data-arriving={!current.first || undefined}
              data-leaving={fading || undefined}
              class="flex min-w-0 items-center gap-3 text-hint font-medium"
            >
              {@render say(current.view)}
            </div>
          {/key}
          {#if !current.alone}
            <div
              data-bar="actions"
              data-leaving={(fading && alone) || undefined}
              class={cn(
                "flex gap-2",
                stacked
                  ? "shrink-0 flex-col @min-[40rem]:flex-row"
                  : "min-w-0 flex-wrap items-center",
              )}
            >
              {@render actions()}
            </div>
          {/if}
        </div>
      </div>
    {/if}
  </div>
{/if}
