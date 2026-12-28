<script lang="ts">
  import type { VirtualFigure } from "../../../lib/points/virtual-strategies.constants";
  import type { VirtualFigureType } from "../../../lib/points/virtual-strategies";
  import InfoTip from "../../ui/InfoTip.svelte";
  import RichText from "../../ui/RichText.svelte";

  // ! `sorted`: the figure the list is sorted by, told by its label.
  type VirtualFiguresPropsType = {
    figures: VirtualFigureType[];
    sorted?: VirtualFigure;
    class?: string;
  };

  let { figures, sorted, class: className }: VirtualFiguresPropsType = $props();
</script>

<dl class={["grid grid-cols-2 gap-x-4 gap-y-2 @md:grid-cols-3", className]} data-virtual-result>
  {#each figures as figure (figure.key)}
    <div class="flex min-w-0 flex-col" data-figure={figure.key}>
      <dt
        class={[
          "flex min-h-5 items-center gap-1 text-xs",
          figure.key === sorted ? "font-semibold text-foreground" : "text-muted-foreground",
        ]}
      >
        {figure.label}
        {#if figure.hint}<InfoTip title={figure.label} text={figure.hint} />{/if}
      </dt>
      <dd class={["text-sm tabular-nums", figure.tone]}><RichText text={figure.value} /></dd>
    </div>
  {/each}
</dl>
