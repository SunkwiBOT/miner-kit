import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { ownChannel } from "../../platform/links";

// ! What tells an account's own channel: an account of a file, not added yet, has no more than that.
export type ChannelOwnerType = Pick<AccountSnapshotType, "id" | "login" | "settings"> &
  Partial<AccountSnapshotType>;

// ! The platform credits neither points nor Drops on an account's own channel, told by its
// channel id (`ChannelType.id`) in any case, as the core compares it, whatever its name reads now.
export const ownsChannel = (account: ChannelOwnerType, channelId: string | undefined): boolean =>
  sameChannel(ownChannel(account), channelId);

const sameChannel = (own: string | null, channelId: string | undefined): boolean =>
  own !== null && channelId !== undefined && own.toLowerCase() === channelId.toLowerCase();

// ! None of these accounts is offered a channel one of them owns.
export const ownedByAny = (
  accounts: AccountSnapshotType[],
  channelId: string | undefined,
): boolean => accounts.some((account) => ownsChannel(account, channelId));

// ! A list taken from elsewhere (another account, a file) without this account's own channel, which
// the core refuses with the whole save; one it already stores stays. A channel whose id is not
// known is told by its login.
export const withoutOwnChannel = <T extends { login: string }>(
  account: ChannelOwnerType,
  streamers: T[],
  channelId: (login: string) => string | undefined,
): T[] => {
  const stored = account.settings.channel_points.streamers;

  return streamers.filter(
    ({ login }) =>
      !(login === account.login || ownsChannel(account, channelId(login) ?? login)) ||
      stored.some((streamer) => streamer.login === login),
  );
};

// ! What a typed search names exactly: the channel's login or its display name.
export const searchesChannel = (
  query: string,
  channel: { login: string; display_name: string },
): boolean => {
  const typed = query.trim().replace(/^@/, "").toLowerCase();

  return typed === channel.login.toLowerCase() || typed === channel.display_name.toLowerCase();
};
