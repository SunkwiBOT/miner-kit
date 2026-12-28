import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { loginExcluded } from "../accounts/exclusions.utils";
import { coreLimits } from "../state/limits";
import { MINUTE_MS } from "../time/time.constants";

type DemoOwnerType = { id: string; settings: AccountSettingsType };
type DemoChannelRefType = { id: string; login: string };

const left = new Map<string, number>();

const keyOf = (accountId: string, channelId: string): string => `${accountId}:${channelId}`;

export const demoChangeChannel = (accountId: string, channelId: string): void => {
  left.set(
    keyOf(accountId, channelId),
    Date.now() + coreLimits().channel_break_minutes * MINUTE_MS,
  );
};

// ! As the core: no place watches a channel left for a while, nor an excluded one.
export const demoWatchable = (account: DemoOwnerType, channel: DemoChannelRefType): boolean =>
  (left.get(keyOf(account.id, channel.id)) ?? 0) <= Date.now() &&
  !loginExcluded(account.settings.exclusions, channel.login);

export const demoOnlyExcluded = (account: DemoOwnerType, logins: string[]): boolean =>
  logins.length > 0 && logins.every((login) => loginExcluded(account.settings.exclusions, login));
