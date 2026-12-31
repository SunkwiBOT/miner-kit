import { copyFarmSettings } from "../../platform/farm";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { withoutOwnChannel } from "./own-channel";
import { fromElsewhere } from "../points/follow-sync.utils";
import { withOwnStrategies } from "../points/strategies";
import { jsonCopy } from "./settings-file";
import { allSettingsCopied, changeAccounts, settingsCopied } from "../state/bulk.svelte";
import type { AccountChangeType } from "../state/bulk.utils";
import { realBetsAgreed } from "../state/real-bets.svelte";
import { accountPerson } from "../text.utils";

export type SettingsCopyType = { drops: boolean; points: boolean };

export const EVERY_SETTING: SettingsCopyType = { drops: true, points: true };

export const nothingCopied = ({ drops, points }: SettingsCopyType): boolean => !drops && !points;

const channelIdIn =
  (source: AccountSnapshotType) =>
  (login: string): string | undefined =>
    source.streamers.find((view) => view.login === login)?.channel?.id;

// ! The accounts whose own channel the source lists: it stays out of theirs.
export const ownChannelsLeftOut = (
  source: AccountSnapshotType,
  targets: AccountSnapshotType[],
  { points }: SettingsCopyType,
): AccountSnapshotType[] => {
  const { streamers } = source.settings.channel_points;

  return points
    ? targets.filter(
        (target) =>
          withoutOwnChannel(target, streamers, channelIdIn(source)).length < streamers.length,
      )
    : [];
};

// ! What a copy does to one account.
export const settingsTaken = (
  source: AccountSnapshotType,
  { drops, points }: SettingsCopyType,
): AccountChangeType => {
  const copied = jsonCopy(source.settings);

  return (settings, target) => {
    if (drops) {
      copyFarmSettings(settings, copied);
    }

    if (points) {
      // ! The target keeps its predictions as long as before: a shorter time would erase some.
      settings.channel_points = withOwnStrategies(settings.channel_points.strategies, {
        ...structuredClone(copied.channel_points),
        streamers: withoutOwnChannel(
          target,
          structuredClone(copied.channel_points.streamers),
          channelIdIn(source),
        ),
        prediction_retention: settings.channel_points.prediction_retention,
      });
      fromElsewhere(settings);
    }
  };
};

export const copySettings = async (
  source: AccountSnapshotType,
  targets: AccountSnapshotType[],
  parts: SettingsCopyType,
): Promise<boolean> => {
  const { drops, points } = parts;
  const take = settingsTaken(source, parts);

  if (!(await realBetsAgreed(targets.map((account) => ({ account, changes: [take] }))))) {
    return false;
  }

  return changeAccounts(
    targets.map(({ id }) => id),
    drops && points
      ? allSettingsCopied(accountPerson(source))
      : settingsCopied(drops, accountPerson(source)),
    take,
  );
};
