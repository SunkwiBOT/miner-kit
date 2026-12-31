<script lang="ts">
  import { accountName, accountNames } from "../../lib/accounts/account-name";
  import type { SummaryPickType } from "../../lib/bindings/SummaryPickType";
  import { accountChannel } from "../../lib/channels/channels.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { channelsOf, strategyName } from "../../lib/points/strategies";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import FormField from "../ui/FormField.svelte";
  import MultiSelect from "../ui/MultiSelect.svelte";
  import { MenuAlign } from "../ui/menu.constants";

  // ! The virtual strategies the summary counts: null for all of them, those to come included.
  type SummaryVirtualPropsType = {
    picks: SummaryPickType[] | null;
    onchange: (picks: SummaryPickType[] | null) => void;
  };

  let { picks, onchange }: SummaryVirtualPropsType = $props();

  const valueOf = ({ account_id, strategy_id }: SummaryPickType): string =>
    `${account_id} ${strategy_id}`;

  const accounts = $derived(app.snapshot?.accounts ?? []);
  const rows = $derived(
    accounts.flatMap((account) => {
      const { strategies, ...points } = account.settings.channel_points;

      return strategies
        .filter(({ real }) => !real)
        .map((strategy) => {
          const pick = { account_id: account.id, strategy_id: strategy.id };
          const channels = channelsOf({ ...points, strategies }, strategy.id).map((login) => {
            const channel = accountChannel(account, login);

            return { key: login, url: channel?.avatar_url, name: channel?.display_name ?? login };
          });

          return {
            pick,
            option: {
              value: valueOf(pick),
              label: strategyName(strategy, strategies),
              names: [
                ...accountNames(account),
                ...channels.flatMap(({ key, name }) => [key, name]),
              ],
              people: channels,
              ...(accounts.length > 1 ? { group: accountName(account) } : {}),
            },
          };
        });
    }),
  );
  const options = $derived(rows.map(({ option }) => option));
  const values = $derived.by(() => {
    const picked = picks === null ? null : new Set(picks.map(valueOf));

    return options.map(({ value }) => value).filter((value) => picked?.has(value) ?? true);
  });
</script>

{#if options.length === 0}
  <p class="text-hint text-muted-foreground">{t.summary_virtual_none()}</p>
{:else}
  <FormField
    id="summary-strategies"
    label={t.summary_strategies()}
    hint={t.summary_strategies_hint()}
  >
    <div data-summary-virtual>
      <MultiSelect
        {values}
        {options}
        label={t.summary_strategies()}
        allLabel={t.bets_all_strategies()}
        noneLabel={t.summary_strategies_none()}
        countLabel={(count) => t.summary_strategies_count({ strategyCount: strong(count) })}
        align={MenuAlign.LEFT}
        searchable={true}
        onchange={(next) =>
          onchange(
            next.length === rows.length
              ? null
              : rows.flatMap(({ pick, option }) => (next.includes(option.value) ? [pick] : [])),
          )}
      />
    </div>
  </FormField>
{/if}
