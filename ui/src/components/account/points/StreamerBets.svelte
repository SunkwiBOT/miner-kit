<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import {
    realStrategyOf,
    strategyName,
    virtualStrategiesOf,
  } from "../../../lib/points/strategies";
  import { strong } from "../../../lib/text.utils";
  import Icon from "../../ui/Icon.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";

  // ! In a channel's window: the strategies that bet there, and the way to them. Their settings live
  // in the « Bets » tab alone.
  type StreamerBetsPropsType = {
    account: AccountSnapshotType;
    login: string;
    onopen: () => void;
  };

  let { account, login, onopen }: StreamerBetsPropsType = $props();

  const points = $derived(account.settings.channel_points);
  const streamer = $derived(points.streamers.find((one) => one.login === login));
  const real = $derived(streamer && realStrategyOf(points, streamer));
  const tried = $derived(streamer ? virtualStrategiesOf(points, streamer) : []);
  const named = $derived((strategy: (typeof tried)[number]): string =>
    strong(strategyName(strategy, points.strategies)),
  );
</script>

<div class="flex items-start gap-3 self-start rounded-lg border p-3" data-streamer-bets>
  <Icon name={IconName.TROPHY} size={18} class="mt-0.5 shrink-0 text-primary-emphasis" />
  <span class="flex min-w-0 flex-1 flex-col gap-0.5">
    <span class="text-sm font-semibold">{t.bets_tab()}</span>
    <span class="text-hint text-muted-foreground">
      <RichText
        text={real
          ? real.predictions.enabled
            ? t.bets_channel_real({ name: named(real) })
            : t.bets_channel_real_off({ name: named(real) })
          : t.bets_channel_none()}
      />
    </span>
    {#each tried as strategy (strategy.id)}
      <span class="text-hint text-muted-foreground">
        <RichText text={t.bets_channel_virtual({ name: named(strategy) })} />
      </span>
    {/each}
  </span>
  <TextButton
    label={t.home_open()}
    icon={IconName.ARROW_RIGHT}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={onopen}
  />
</div>
