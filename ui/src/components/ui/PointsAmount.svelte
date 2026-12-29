<script lang="ts">
  import { cn } from "$lib/utils";
  import { nameText } from "../../lib/text.utils";
  import { pointsLook } from "../../platform/points-look.svelte";
  import PointsIcon from "./PointsIcon.svelte";
  import Tip from "./Tip.svelte";
  import Value from "./Value.svelte";
  import { INLINE_PICTURE_CLASSES, INLINE_PICTURE_GAP_CLASSES } from "./ui.constants";

  type PointsAmountPropsType = {
    text: string;
    login: string | undefined;
    // ! With the name the channel gave its points, when it gave one.
    named?: boolean;
    // ! In a tip or a control, where nothing else can open: a long name wraps instead of being cut.
    plain?: boolean;
  };

  let { text, login, named = false, plain = false }: PointsAmountPropsType = $props();

  const name = $derived(named && login ? pointsLook(login)?.name : undefined);
</script>

<span
  class={cn(
    "inline-flex max-w-full items-baseline align-baseline tabular-nums",
    INLINE_PICTURE_GAP_CLASSES,
    name && plain ? "flex-wrap" : "whitespace-nowrap",
  )}
  data-points-amount
>
  <span class={INLINE_PICTURE_CLASSES}>
    <PointsIcon {login} named={name !== undefined} />
  </span><Value {text} />{#if name && plain}<span
      class="font-normal break-words"
      translate="no"
      data-points-name
    >
      {name}
    </span>{:else if name}<Tip text={nameText(name)} whenCut={true}>
      {#snippet children(props)}
        <span
          {...props}
          tabindex="-1"
          class="max-w-28 min-w-0 truncate sm:max-w-48 font-normal"
          translate="no"
          data-points-name
        >
          {name}
        </span>
      {/snippet}
    </Tip>{/if}
</span>
