import type { QueueItemType } from "../bindings/QueueItemType";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import { formatDate } from "../time/time.utils";
import {
  type CampaignStateViewType,
  followedChannelView,
  queueReasonView,
  rescuedView,
} from "./campaign-states.utils";

// ! What the « Why? » of a row says: the reasons that chose it, then what delays it.
export type WhyType = { reasons: CampaignStateViewType[]; delays: CampaignStateViewType[] };

// ! A queued campaign: what puts it ahead of its turn, the farm list's row that ranks it, what
// chose the channel it is watched on, then its block (set aside, no live
// channel…), as the queue itself says them.
export const queueWhy = (item: QueueItemType, block: CampaignStateViewType | null): WhyType => ({
  reasons: [
    ...(item.rescued ? [rescuedView()] : []),
    queueReasonView(item.reason),
    ...(item.followed_channel ? [followedChannelView()] : []),
  ],
  delays: item.blocked && block ? [block] : [],
});

export const campaignDates = (startsAt: string | number, endsAt: string | number): string =>
  t.overview_dates({
    start: strong(formatDate(startsAt, true)),
    end: strong(formatDate(endsAt, true)),
  });
