<script lang="ts">
  import type { Snippet } from "svelte";

  import { DialogFooter } from "$lib/components/ui/dialog";
  import { cn } from "$lib/utils";

  type DialogActionsPropsType = {
    children: Snippet;
    // ! What removes the thing the window is about: at the start of the row, away from the others.
    removal?: Snippet | undefined;
    // ! In a small window, a button alone takes its whole width.
    small: boolean;
  };

  let { children, removal, small }: DialogActionsPropsType = $props();
</script>

<!-- ! However many, the actions stay inside the frame: a phone stacks them full width, the main one lowest;
wider, the row wraps onto the next line, the main one still last. With a removal, a phone puts it beside
the others, above the main one. -->
<DialogFooter
  class={cn(
    "m-0 shrink-0 flex-col bg-popover px-5 py-3.5 sm:flex-row sm:flex-wrap",
    small && "[&>:only-child]:w-full",
    removal && "flex-row flex-wrap max-sm:*:min-w-fit max-sm:*:flex-1 max-sm:*:last:basis-full",
  )}
>
  {#if removal}
    <div class="flex max-sm:*:w-full sm:mr-auto" data-window-removal>{@render removal()}</div>
  {/if}
  {@render children()}
</DialogFooter>
