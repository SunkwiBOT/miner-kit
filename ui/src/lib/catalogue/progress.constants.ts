import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";

export enum ProgressState {
  CLAIMABLE = "CLAIMABLE",
  MINING = "MINING",
  SET_ASIDE = "SET_ASIDE",
  IN_PROGRESS = "IN_PROGRESS",
  NOT_STARTED = "NOT_STARTED",
  NOT_MINABLE = "NOT_MINABLE",
  IGNORED = "IGNORED",
  CLAIMED = "CLAIMED",
  OWNED = "OWNED",
  // ! Not among the account's campaigns, and why.
  ENDED = "ENDED",
  UPCOMING = "UPCOMING",
  UNREAD = "UNREAD",
  NEEDS_BADGE = "NEEDS_BADGE",
  NEEDS_SUB = "NEEDS_SUB",
  NOT_OFFERED = "NOT_OFFERED",
}

export const NO_BAR_STATES: ReadonlySet<ProgressState> = new Set([
  ProgressState.CLAIMED,
  ProgressState.OWNED,
  ProgressState.ENDED,
  ProgressState.UPCOMING,
  ProgressState.UNREAD,
  ProgressState.NEEDS_BADGE,
  ProgressState.NEEDS_SUB,
  ProgressState.NOT_OFFERED,
]);

// ! What the reason names: when the campaign ended or starts, the badge to get first.
export type AbsenceType = { at?: string; badge?: string };

export type AccountProgressType = {
  account: AccountSnapshotType;
  state: ProgressState;
  current: number;
  required: number;
  minable: boolean;
  // ! The subscriptions its rewards still wait for, 0 when none does.
  subsRequired: number;
  setAsideUntil: string | null;
  absence?: AbsenceType;
};

export const ALL_PROGRESS = "ALL";
