import { copyFarmSettings } from "../../platform/farm";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { withoutOwnChannel } from "./own-channel";
import { fromElsewhere } from "../points/follow-sync.utils";
import { jsonCopy } from "./settings-file";
import { allSettingsCopied, changeAccounts, settingsCopied } from "../state/bulk.svelte";
import type { AccountChangeType } from "../state/bulk.utils";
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

export const copySettings = (
  source: AccountSnapshotType,
  targets: AccountSnapshotType[],
  { drops, points }: SettingsCopyType,
): Promise<boolean> => {
  const copied = jsonCopy(source.settings);

  const take: AccountChangeType = (settings, target) => {
    if (drops) {
      copyFarmSettings(settings, copied);
    }

    if (points) {
      // ! The target keeps its predictions as long as before: a shorter time would erase some.
      settings.channel_points = {
        ...structuredClone(copied.channel_points),
        streamers: withoutOwnChannel(
          target,
          structuredClone(copied.channel_points.streamers),
          channelIdIn(source),
        ),
        prediction_retention: settings.channel_points.prediction_retention,
      };
      fromElsewhere(settings);
    }
  };

  return changeAccounts(
    targets.map(({ id }) => id),
    drops && points
      ? allSettingsCopied(accountPerson(source))
      : settingsCopied(drops, accountPerson(source)),
    take,
  );
};
