import type { Component } from "svelte";

import type { CountedType, FreeReason } from "../accounts/places.utils";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { pointsLook } from "../../platform/points-look.svelte";
import { number, points } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { pointsText, strong } from "../text.utils";

// ! How much more a subscribed channel gives per minute, from the lowest tier to the highest:
// the same value twice for a platform with one rate.
export type SubPointsMultipliersType = { min: number; max: number };

export const subscriberPriorityHint = ({ min, max }: SubPointsMultipliersType): string =>
  min === max
    ? t.channel_points_subscriber_priority_hint({ multiplier: strong(number(min)) })
    : t.channel_points_subscriber_priority_hint_multipliers({
        minMultiplier: strong(number(min)),
        maxMultiplier: strong(number(max)),
      });

// ! An amount with the name the channel gave its points, where the words around it have none.
export const namedPoints = (amount: number, login?: string): string =>
  pointsText(number(amount), login, login && pointsLook(login)?.name);

// ! An amount and what it counts: the name the channel gave its points, else the platform's words.
export const pointsAmount = (count: number, login: string | undefined): string =>
  login && pointsLook(login)?.name
    ? namedPoints(count, login)
    : t.ev_points_amount({ count, points: points(count, login) });

// ! A channel whose bets stopped at its loss limit: what they lost, the limit, and where a new
// count starts from.
export const bettingStoppedText = (
  login: string | undefined,
  lost: number,
  // ! None once the strategy that bets there has no limit: the stop stays all the same.
  limit: number | null,
): string => {
  if (limit === null) {
    return t.betting_stopped_notice_kept({
      lost: namedPoints(lost, login),
      start: points(0, login),
    });
  }

  return t.betting_stopped_notice({
    lost: namedPoints(lost, login),
    limit: points(limit, login),
    start: points(0, login),
  });
};

// ! A platform's own way to support the project from an idle slot's tip, when the account does not
// yet: the free places' sentence with the offer in it, its button (the channel's own login, for its
// picture), what it turns on, and what tells more about it.
export type SupportOfferType = {
  free: (reason: FreeReason, count: CountedType) => string;
  label: () => string;
  // ! The offer as a card of an empty channels page: its name and what it does.
  title: () => string;
  hint: () => string;
  login: string;
  enable: () => Promise<boolean>;
  more: () => void;
};

export type SupportOfferOfType = (account: AccountSnapshotType) => SupportOfferType | null;

// ! A notice the app shows above an account's channel points page; `besideChannels` while the
// channels list is the tab shown.
export type PointsBannerPropsType = {
  account: AccountSnapshotType;
  besideChannels: boolean;
  onchannels: () => void;
  // ! Drawn again beside the page's tabs: its « ? » once closed.
  help?: boolean;
};

// ! The texts of the app's support channel's own row in the channels list.
export type SupportSlotType = { hint: (follows: boolean) => string; keep: () => string };

// ! The one « Support » badge (`SupportBadge`): its label, and its popover's title and body.
export type SupportBadgeType = { label: () => string; title: () => string; details: Component };
