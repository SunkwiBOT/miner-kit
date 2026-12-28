import { streamerView } from "../accounts/streamer-view.utils";
import { BalanceOrder } from "../bindings/BalanceOrder";
import { PointsReason } from "../bindings/PointsReason";
import { t } from "../i18n/i18n.svelte";
import type { PointsRuleViewType } from "./viewing-order";

const BALANCE_ORDERS: Record<BalanceOrder, () => string> = {
  [BalanceOrder.FEWEST_FIRST]: () => t.channel_points_balance_fewest(),
  [BalanceOrder.MOST_FIRST]: () => t.channel_points_balance_most(),
};

// ! The viewing order's rule on the channel points balances, the same on every platform.
export const BALANCE_RULE: PointsRuleViewType = {
  reasons: [PointsReason.BALANCE],
  title: () => t.channel_points_balance_priority(),
  text: () => t.channel_points_balance_priority_hint(),
  summary: () => t.channel_points_balance_priority(),
  toggle: {
    on: (settings) => settings.channel_points.balance_priority,
    set: (settings, on) => (settings.channel_points.balance_priority = on),
  },
  choice: {
    value: (settings) => settings.channel_points.balance_order,
    options: () =>
      Object.values(BalanceOrder).map((order) => ({
        value: order,
        label: BALANCE_ORDERS[order](),
      })),
    set: (settings, value) => {
      const order = Object.values(BalanceOrder).find((one) => one === value);

      if (order) settings.channel_points.balance_order = order;
    },
  },
  takes: (account, login) => streamerView(account, login)?.points.enabled === true,
};
