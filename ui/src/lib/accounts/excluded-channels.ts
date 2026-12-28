import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { ExcludedChannelType } from "../bindings/ExcludedChannelType";
import { knownChannels } from "../channels/channels.svelte";
import { changeAccounts, channelExclusionChange } from "../state/bulk.svelte";
import { ChangeKind } from "../state/state.constants";
import type { TextPersonType } from "../text.utils";
import { sidesText } from "./exclusion-edits";
import { EXCLUSION_SIDES } from "./exclusions.utils";

export const excludedPerson = (channel: ExcludedChannelType): TextPersonType => ({
  name: channel.display_name || channel.login,
  avatar: knownChannels[channel.login]?.avatar_url,
  channel: channel.login,
});

const setExcluded = (
  settings: AccountSettingsType,
  { id, login, display_name }: ExcludedChannelType,
  on: boolean,
): void => {
  const others = settings.exclusions.channels.filter((channel) => channel.id !== id);

  if (on !== others.length < settings.exclusions.channels.length) {
    settings.exclusions.channels = on ? [{ id, login, display_name }, ...others] : others;
  }
};

// ! Saved at once, as every exclusion.
export const excludeChannel = (
  account: AccountSnapshotType,
  channel: ExcludedChannelType,
  on: boolean,
): Promise<boolean> =>
  changeAccounts(
    [account.id],
    channelExclusionChange(
      on ? ChangeKind.EXCLUSION_ADDED : ChangeKind.EXCLUSION_REMOVED,
      excludedPerson(channel),
      sidesText(EXCLUSION_SIDES),
    ),
    (settings) => setExcluded(settings, channel, on),
  );
