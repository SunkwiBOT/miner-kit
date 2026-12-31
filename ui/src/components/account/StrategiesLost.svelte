<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { type AccountChangeType, strategiesLost } from "../../lib/state/bulk.utils";
  import { strong } from "../../lib/text.utils";
  import Notice from "../ui/Notice.svelte";
  import { NoticeTone } from "../ui/ui.constants";

  // ! Said before settings from elsewhere replace strategies that have bets: their history goes.
  type StrategiesLostPropsType = {
    targets: { account: AccountSnapshotType; changes: AccountChangeType[] }[];
  };

  let { targets }: StrategiesLostPropsType = $props();

  const lost = $derived(
    targets
      .map(({ account, changes }) => strategiesLost(account, changes))
      .reduce(
        (sum, one) => ({
          strategies: sum.strategies + one.strategies,
          bets: sum.bets + one.bets,
        }),
        { strategies: 0, bets: 0 },
      ),
  );
</script>

{#if lost.strategies > 0}
  <div data-strategies-lost>
    <Notice
      tone={NoticeTone.WARNING}
      text={t.bets_strategies_lost({
        strategies: strong(number(lost.strategies)),
        bets: strong(number(lost.bets)),
      })}
    />
  </div>
{/if}
