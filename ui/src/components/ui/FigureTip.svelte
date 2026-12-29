<script lang="ts">
  import type { Snippet } from "svelte";

  import Tip from "./Tip.svelte";

  // ! A figure or an icon that says nothing by itself: what it is, on hover, focus and tap.
  type FigureTipPropsType = { text: string; children: Snippet };

  let { text, children: figure }: FigureTipPropsType = $props();
</script>

<Tip {text} tap={true}>
  {#snippet children(props)}
    <span
      {...props}
      class="inline-flex max-w-full min-w-0 cursor-help items-baseline rounded-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
      data-figure-tip
    >
      {@render figure()}
    </span>
  {/snippet}
</Tip>
