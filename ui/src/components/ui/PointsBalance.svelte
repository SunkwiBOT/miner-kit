<script lang="ts">
  import type { Snippet } from "svelte";

  import { number } from "../../lib/format.utils";
  import { namedPoints } from "../../lib/points/points.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import { APP_TITLE } from "../../platform/platform.constants";
  import FigureTip from "./FigureTip.svelte";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import PointsAmount from "./PointsAmount.svelte";
  import { BalanceAlign } from "./ui.constants";

  type PointsBalancePropsType = {
    login: string;
    balance: number;
    earned: number;
    align: BalanceAlign;
    // ! The platform's own figure beside the session's earnings.
    extra?: Snippet;
    children?: Snippet;
  };

  let { login, balance, earned, align, extra, children }: PointsBalancePropsType = $props();

  const ALIGN_CLASSES: Record<BalanceAlign, string> = {
    [BalanceAlign.START]: "items-start text-left",
    [BalanceAlign.END]: "min-w-26 items-end text-right",
    [BalanceAlign.WRAP]: "items-start text-left @sm:min-w-26 @sm:items-end @sm:text-right",
  };
</script>

<span data-slot="points-balance" class={["flex shrink-0 flex-col gap-0.5", ALIGN_CLASSES[align]]}>
  <FigureTip text={t.points_balance({ points: namedPoints(balance, login) })}>
    <PointsAmount text={number(balance)} {login} named />
  </FigureTip>
  {#if earned > 0 || extra}
    <Parts class="text-xs text-muted-foreground tabular-nums">
      {#if earned > 0}<Part class="items-center">
          <span class="text-success-foreground">
            <FigureTip text={t.points_earned_hint({ appName: strong(APP_TITLE) })}>
              <PointsAmount text={`+${number(earned)}`} {login} />
            </FigureTip>
          </span>
        </Part>{/if}
      {#if extra}<Part>{@render extra()}</Part>{/if}
    </Parts>
  {/if}
  {#if children}<span
      class={[
        "flex flex-col text-xs text-muted-foreground",
        align === BalanceAlign.END ? "items-end" : "items-start",
      ]}
    >
      {@render children()}
    </span>{/if}
</span>
