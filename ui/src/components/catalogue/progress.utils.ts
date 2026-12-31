import { accountUnread } from "../../lib/accounts/places.utils";
import { formatDate, relativeTime } from "../../lib/time/time.utils";
import { PLATFORM_PLACES } from "../../platform/page-views";
import { t } from "../../lib/i18n/i18n.svelte";
import { strong } from "../../lib/text.utils";
import type { IconName } from "../../lib/icons.constants";
import { ProgressState, type AccountProgressType } from "../../lib/catalogue/progress.constants";
import {
  CLAIMED_VIEW,
  IGNORED_VIEW,
  MINING_VIEW,
  NOT_MINABLE_VIEW,
  OWNED_VIEW,
  READY_VIEW,
  SET_ASIDE_VIEW,
} from "../../lib/badge-views.constants";
import { BadgeMeaning } from "../../lib/badge-meanings.constants";

type ProgressBadgeType = {
  text: () => string;
  meaning: BadgeMeaning;
  icon?: IconName;
  hint?: (entry: AccountProgressType, now: number) => string | undefined;
};

export const PROGRESS_BADGES: Record<ProgressState, ProgressBadgeType> = {
  [ProgressState.CLAIMABLE]: READY_VIEW,
  [ProgressState.MINING]: MINING_VIEW,
  [ProgressState.SET_ASIDE]: {
    ...SET_ASIDE_VIEW,
    hint: (entry, now) =>
      entry.setAsideUntil
        ? t.badge_hint_blocked_set_aside({
            retryTime: strong(relativeTime(entry.setAsideUntil, now)),
          })
        : "",
  },
  [ProgressState.IN_PROGRESS]: {
    text: () => t.campaigns_filter_in_progress(),
    meaning: BadgeMeaning.PENDING,
    hint: () => t.badge_hint_in_progress(),
  },
  [ProgressState.NOT_STARTED]: {
    text: () => t.badge_progress_not_started(),
    meaning: BadgeMeaning.PENDING,
  },
  [ProgressState.NOT_MINABLE]: NOT_MINABLE_VIEW,
  [ProgressState.IGNORED]: IGNORED_VIEW,
  [ProgressState.CLAIMED]: CLAIMED_VIEW,
  [ProgressState.OWNED]: OWNED_VIEW,
  [ProgressState.ENDED]: {
    text: () => t.badge_progress_ended(),
    meaning: BadgeMeaning.OFF,
    hint: ({ absence }) =>
      t.badge_hint_progress_ended({ date: strong(formatDate(absence?.at ?? "", false)) }),
  },
  [ProgressState.UPCOMING]: {
    text: () => t.badge_progress_upcoming(),
    meaning: BadgeMeaning.PENDING,
    hint: ({ absence }) =>
      t.badge_hint_progress_upcoming({ date: strong(formatDate(absence?.at ?? "", false)) }),
  },
  [ProgressState.UNREAD]: {
    text: () => t.badge_progress_unread(),
    meaning: BadgeMeaning.OFF,
    hint: ({ account }) => accountUnread(account, PLATFORM_PLACES) ?? undefined,
  },
  [ProgressState.NEEDS_BADGE]: {
    text: () => t.badge_progress_needs_badge(),
    meaning: BadgeMeaning.ATTENTION,
    hint: ({ absence }) =>
      t.badge_hint_progress_needs_badge({ badge: strong(absence?.badge ?? "") }),
  },
  [ProgressState.NEEDS_SUB]: {
    text: () => t.campaign_progress_sub_required(),
    meaning: BadgeMeaning.ATTENTION,
    hint: () => t.badge_hint_sub_only(),
  },
  [ProgressState.NOT_OFFERED]: {
    text: () => t.badge_progress_not_offered(),
    meaning: BadgeMeaning.OFF,
  },
};

export type ProgressCountType = { state: ProgressState; count: number };

export const progressSummary = (entries: readonly AccountProgressType[]): ProgressCountType[] =>
  Object.values(ProgressState)
    .map((state) => ({ state, count: entries.filter((entry) => entry.state === state).length }))
    .filter((item) => item.count > 0);
