<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import ChipRemoveButton from "./ChipRemoveButton.svelte";

  // ! One item of a list the user makes, its × at its end: as wide as the chip is tall, so the cross
  // stands in the middle of its own part.
  type ChipPropsType = {
    name: string;
    class?: string;
    onremove: () => void;
    children: Snippet;
  };

  let { name, class: className, onremove, children }: ChipPropsType = $props();
</script>

<span
  class={cn(
    "inline-flex h-8 max-w-full items-stretch overflow-hidden rounded-md border text-sm",
    className,
  )}
  data-chip
>
  {@render children()}
  <ChipRemoveButton {name} class="h-full w-7.5 rounded-none" onclick={onremove} />
</span>
