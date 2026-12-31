import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { type AbsenceType, ProgressState } from "./progress.constants";

// ! What is known of a campaign, or of what gives a badge, that an account's own campaigns do not hold.
type AbsentType = {
  startsAt: string | undefined;
  endsAt: string | undefined;
  // ! Its rewards: an account that received them all has no campaign left to show.
  dropIds: string[];
  subs: number;
  // ! The badge to get first, by its name, while the account does not own it.
  badge: string | undefined;
};

// ! Why an account does not have it: what is certain first, the platform's own choice when nothing is.
export const absenceOf = (
  account: AccountSnapshotType,
  { startsAt, endsAt, dropIds, subs, badge }: AbsentType,
): { state: ProgressState; absence?: AbsenceType } => {
  const now = Date.now();

  if (dropIds.length > 0 && dropIds.every((id) => id in account.drop_dates)) {
    return { state: ProgressState.CLAIMED };
  }

  if (endsAt && Date.parse(endsAt) <= now) {
    return { state: ProgressState.ENDED, absence: { at: endsAt } };
  }

  if (startsAt && Date.parse(startsAt) > now) {
    return { state: ProgressState.UPCOMING, absence: { at: startsAt } };
  }

  if (!account.inventory_read_at) {
    return { state: ProgressState.UNREAD };
  }

  if (badge) {
    return { state: ProgressState.NEEDS_BADGE, absence: { badge } };
  }

  return { state: subs > 0 ? ProgressState.NEEDS_SUB : ProgressState.NOT_OFFERED };
};
