import { datedFileName } from "../api/download";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { AccountsFileProblem } from "../bindings/AccountsFileProblem";
import type { BetStrategyType } from "../bindings/BetStrategyType";
import type { ChannelPointsSettingsType } from "../bindings/ChannelPointsSettingsType";
import type { FarmRowType } from "../bindings/FarmRowType";
import type { FileSignInType } from "../bindings/FileSignInType";
import type { FollowSyncOptionsType } from "../bindings/FollowSyncOptionsType";
import type { FollowSyncSettingsType } from "../bindings/FollowSyncSettingsType";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { sameValue } from "../compare.utils";
import { randomId } from "../ids.utils";
import { asTitle, mergeFilters, mergeTitles } from "../points/accepted-titles";
import { fromElsewhere } from "../points/follow-sync.utils";
import { realStrategyOf, virtualStrategiesOf, withOwnStrategies } from "../points/strategies";
import { type ChannelOwnerType, withoutOwnChannel } from "./own-channel";
import { VALUE_SWITCHES } from "./predictions.utils";
import { coreLimits } from "../state/limits";
import { AccountSettingsSection } from "../state/routes.constants";
import { PLATFORM_SETTINGS_PARTS } from "../../platform/settings-file";

// ! One shape for the export and the import of accounts' settings.
const SETTINGS_FILE_VERSION = 2;

// ! A file of before the named strategies: each channel holds its own bets.
const CHANNEL_BETS_VERSION = 1;

type NewOnesType = { newStreamer: StreamerSettingsType; newStrategy: BetStrategyType };

// ! The core leaves an unset one out of the snapshot; a file writes it as `null`, or a reader could
// not tell « none » from a setting its writer did not know.
const SAID_WHEN_UNSET = ["filter", "min_odds", "loss_limit"] as const;

type FilePredictionsType = Omit<PredictionSettingsType, (typeof SAID_WHEN_UNSET)[number]> & {
  [Key in (typeof SAID_WHEN_UNSET)[number]]?: PredictionSettingsType[Key] | null;
} & {
  // ! What a file of before the lists of titles holds.
  outcome_title?: string;
  title_filter?: string;
};

type FileStrategyType = Omit<BetStrategyType, "predictions"> & {
  predictions: FilePredictionsType;
};

// ! What a channel, or the ones to come, held in a file of `CHANNEL_BETS_VERSION`.
type ChannelBetsType = {
  predictions?: FilePredictionsType;
  virtual_strategies?: Omit<FileStrategyType, "real">[];
};

type FileChannelPointsType = Omit<
  ChannelPointsSettingsType,
  "strategies" | "streamers" | "follow_sync"
> & {
  strategies?: FileStrategyType[];
  streamers: (StreamerSettingsType & ChannelBetsType)[];
  follow_sync: Omit<FollowSyncSettingsType, "options"> & {
    options: FollowSyncOptionsType & ChannelBetsType;
  };
};

type FileSettingsType = Partial<
  Omit<AccountSettingsType, "channel_points"> & { channel_points: FileChannelPointsType }
>;

type SettingsFileEntryType = {
  login: string;
  display_name: string;
  // ! Only the parts chosen for the file, and an older version's file lacks what came since.
  settings: FileSettingsType;
};

export type SettingsFileType = {
  kind: string;
  version: number;
  exported_at: string;
  accounts: SettingsFileEntryType[];
};

// ! Never carried by a file: whether the account runs and the tips it closed, its own state rather
// than a choice, and its proxy, whose address may hold a password and belongs to that account. Nor
// how long it keeps its predictions (`withoutOwnData`): a shorter time erases those it recorded.
const OWN_DATA = ["enabled", "paused_until", "dismissed_notices", "proxy"] as const;

export type SettingsFileKey = Exclude<keyof AccountSettingsType, (typeof OWN_DATA)[number]>;

// ! What a file is made of, as the sections of an account's settings page and in their order; each
// platform says which part each of its settings belongs to.
export const SETTINGS_PARTS = [
  AccountSettingsSection.ACCOUNT,
  AccountSettingsSection.SLOTS,
  AccountSettingsSection.DROPS,
  AccountSettingsSection.POINTS,
  AccountSettingsSection.EXCLUSIONS,
] as const;

export type SettingsPart = (typeof SETTINGS_PARTS)[number];

// ! `named`: whether the file names this very account; `settings`: what it holds once imported;
// `changes`: whether that differs from now; `ownLeftOut`: whether the file lists the account's own
// channel, which stays out of its list.
export type SettingsImportRowType = {
  account: AccountSnapshotType;
  source: string;
  named: boolean;
  settings: AccountSettingsType;
  changes: boolean;
  ownLeftOut: boolean;
};

// ! Why a file is of no use, whatever its password.
export type UnusableFileProblem = Exclude<
  AccountsFileProblem,
  AccountsFileProblem.PASSWORD_REQUIRED | AccountsFileProblem.WRONG_PASSWORD
>;

export type SettingsImportPlanType =
  | { problem: UnusableFileProblem }
  | {
      problem: null;
      rows: SettingsImportRowType[];
      skipped: string[];
      parts: SettingsPart[];
    };

// ! An account a file brings with its sign-in: `here`, the one it already is, or `null`;
// `settings`: what it holds with the file's, `changes`: whether that differs from now.
export type MovedAccountRowType = {
  signIn: FileSignInType;
  here: AccountSnapshotType | null;
  settings: AccountSettingsType;
  changes: boolean;
};

export type AccountsImportPlanType = { rows: MovedAccountRowType[]; parts: SettingsPart[] };

// ! Through JSON, not `structuredClone`: an account's settings come as a reactive proxy, which
// cannot be cloned.
export const jsonCopy = <T>(value: T): T => JSON.parse(JSON.stringify(value));

const withoutOwnData = (settings: FileSettingsType): FileSettingsType => {
  const copy = jsonCopy(settings);

  for (const key of OWN_DATA) {
    delete copy[key];
  }

  delete copy.channel_points?.prediction_retention;

  return copy;
};

const FILE_KEYS = Object.keys(PLATFORM_SETTINGS_PARTS) as SettingsFileKey[];

const settingsOf = (
  settings: AccountSettingsType,
  parts: readonly SettingsPart[],
): FileSettingsType => {
  const copy = withoutOwnData(settings);

  for (const key of FILE_KEYS) {
    if (!parts.includes(PLATFORM_SETTINGS_PARTS[key])) {
      delete copy[key];
    }
  }

  const points = copy.channel_points;

  for (const { predictions } of points?.strategies ?? []) {
    for (const key of SAID_WHEN_UNSET) {
      predictions[key] ??= null;
    }
  }

  return copy;
};

const partsIn = (entries: SettingsFileEntryType[]): SettingsPart[] =>
  SETTINGS_PARTS.filter((part) =>
    FILE_KEYS.some(
      (key) =>
        PLATFORM_SETTINGS_PARTS[key] === part &&
        entries.some(({ settings }) => settings[key] !== undefined),
    ),
  );

export const settingsEntries = (
  accounts: AccountSnapshotType[],
  parts: readonly SettingsPart[],
): SettingsFileEntryType[] =>
  accounts.map((a) => ({
    login: a.login,
    display_name: a.display_name,
    settings: settingsOf(a.settings, parts),
  }));

export const settingsFile = (
  accounts: AccountSnapshotType[],
  parts: readonly SettingsPart[],
  now: Date,
): SettingsFileType => ({
  kind: coreLimits().accounts_file_kind,
  version: SETTINGS_FILE_VERSION,
  exported_at: now.toISOString(),
  accounts: settingsEntries(accounts, parts),
});

// ! The names the desktop app's save dialogs offer too (`save_accounts_file`,
// `save_account_settings_file`).
export const accountsFileName = (now: Date): string =>
  datedFileName("accounts-sign-in", "json", now.getTime());

export const settingsFileName = (now: Date): string =>
  datedFileName("account-settings", "json", now.getTime());

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

// ! A list the file leaves out is no damage: that setting stays the account's own.
const readable = (part: unknown, list: string): boolean => {
  if (part === undefined) {
    return true;
  }

  const items = isRecord(part) ? (part[list] ?? []) : null;

  return Array.isArray(items) && items.every(isRecord);
};

const isEntry = (value: unknown): value is SettingsFileEntryType =>
  isRecord(value) &&
  typeof value.login === "string" &&
  typeof value.display_name === "string" &&
  isRecord(value.settings) &&
  readable(value.settings.farm, "rows") &&
  readable(value.settings.channel_points, "strategies") &&
  readable(value.settings.channel_points, "streamers");

const entriesIn = (file: Record<string, unknown>): SettingsFileEntryType[] | null => {
  const entries: unknown[] = Array.isArray(file.accounts) ? file.accounts : [];

  return entries.length > 0 &&
    entries.every(isEntry) &&
    new Set(entries.map(({ login }) => login)).size === entries.length
    ? entries
    : null;
};

// ! A row the file does not know comes after every one it follows in the account's own list, as the
// core places one it did not store.
const withOwnRows = (own: FarmRowType[], file: FarmRowType[]): FarmRowType[] => {
  const rows = [...file];

  own.forEach((row, index) => {
    if (!rows.some(({ kind }) => kind === row.kind)) {
      const before = own.slice(0, index).map(({ kind }) => kind);

      rows.splice(rows.findLastIndex(({ kind }) => before.includes(kind)) + 1, 0, row);
    }
  });

  return rows;
};

// ! Every version that exports knew the bet condition: without one, a file says there is none. A
// minimum of odds or a loss limit it does not name may be newer than it: the account's own stays.
const complete = (
  own: PredictionSettingsType,
  { outcome_title, title_filter, ...read }: FilePredictionsType,
): PredictionSettingsType => {
  const said = {
    filter: null,
    ...(outcome_title === undefined
      ? {}
      : { outcome_titles: mergeTitles([asTitle(outcome_title)]) }),
    ...(title_filter === undefined
      ? {}
      : { title_filters: mergeFilters([{ text: title_filter, enabled: true }]) }),
    ...read,
  };
  const predictions: Omit<FilePredictionsType, "outcome_title" | "title_filter"> = {
    ...own,
    ...said,
  };

  // ! A file that names a value and not its switch says it is on.
  for (const key of SAID_WHEN_UNSET) {
    const enabled = VALUE_SWITCHES[key];

    if (key in said && !(enabled in said)) {
      predictions[enabled] = undefined;
    }
  }

  return {
    ...predictions,
    filter: predictions.filter ?? undefined,
    min_odds: predictions.min_odds ?? undefined,
    loss_limit: predictions.loss_limit ?? undefined,
  };
};

// ! A file of `CHANNEL_BETS_VERSION` read as named strategies, the way the core turned its own
// (`predictions/upgrade.rs`): channels with the very same settings share one, and one the account
// has already keeps its place and its bets.
class ChannelBets {
  strategies: BetStrategyType[] = [];
  #own: ChannelPointsSettingsType;
  #fresh: BetStrategyType;

  constructor(own: ChannelPointsSettingsType, fresh: BetStrategyType) {
    this.#own = own;
    this.#fresh = fresh;
  }

  // ! `listed`: what the channel has already, never twice the same one.
  #place(strategy: BetStrategyType, listed: readonly string[]): string {
    const same = (one: BetStrategyType): boolean =>
      one.real === strategy.real &&
      !listed.includes(one.id) &&
      sameValue(one.predictions, strategy.predictions) &&
      (strategy.real || (one.name === strategy.name && one.balance === strategy.balance));
    const taken = this.strategies.find(same);

    if (taken) {
      return taken.id;
    }

    const placed = jsonCopy(this.#own.strategies.find(same) ?? strategy);

    this.strategies.push(placed);

    return placed.id;
  }

  // ! What the file does not say of a channel the account lists stays its own.
  idsOf(holder: ChannelBetsType, own: { strategies: string[] } | undefined): string[] {
    const off = { ...this.#fresh.predictions, enabled: false };
    const real = own && realStrategyOf(this.#own, own);
    const bets = holder.predictions && complete(real?.predictions ?? off, holder.predictions);
    const told = bets ? { ...this.#fresh, id: randomId(), real: true, predictions: bets } : real;
    const tried =
      holder.virtual_strategies?.map((strategy) => ({
        ...strategy,
        real: false,
        predictions: complete(this.#fresh.predictions, strategy.predictions),
      })) ?? (own ? virtualStrategiesOf(this.#own, own) : []);
    const listed: string[] = [];

    // ! Never touched and off, it says nothing.
    if (told && (told.predictions.enabled || !sameValue(told.predictions, off))) {
      listed.push(this.#place(told, listed));
    }

    for (const strategy of tried) {
      listed.push(this.#place(strategy, listed));
    }

    return listed;
  }
}

// ! A file names its channels by their login alone.
const addable = <T extends { login: string }>(account: ChannelOwnerType, streamers: T[]): T[] =>
  withoutOwnChannel(account, streamers, () => undefined);

const pointsRead = (
  account: ChannelOwnerType,
  read: Partial<FileChannelPointsType>,
  { newStreamer, newStrategy }: NewOnesType,
): ChannelPointsSettingsType => {
  const own = jsonCopy(account.settings.channel_points);

  if (!read.streamers) {
    return own;
  }

  const former = read.strategies ? null : new ChannelBets(own, newStrategy);

  const taken = <T extends { strategies: string[] }>(
    base: T,
    from: (Partial<T> & ChannelBetsType) | undefined,
    held: { strategies: string[] } | undefined,
  ): T => {
    const { predictions, virtual_strategies, ...options } = from ?? {};
    const said = options as Partial<T>;

    return {
      ...base,
      ...said,
      ...(former && { strategies: former.idsOf({ predictions, virtual_strategies }, held) }),
    };
  };

  const streamers = addable(account, read.streamers).map((streamer) => {
    const held = own.streamers.find(({ login }) => login === streamer.login);

    return taken(held ?? newStreamer, streamer, held);
  });
  const options = taken(
    own.follow_sync.options,
    read.follow_sync?.options,
    own.follow_sync.options,
  );

  const points: ChannelPointsSettingsType = {
    ...own,
    ...read,
    streamers,
    follow_sync: { ...own.follow_sync, ...read.follow_sync, options },
    strategies:
      former?.strategies ??
      (read.strategies ?? []).map((strategy) => ({
        ...newStrategy,
        ...strategy,
        predictions: complete(
          own.strategies.find(({ id }) => id === strategy.id)?.predictions ??
            newStrategy.predictions,
          strategy.predictions,
        ),
      })),
  };

  // ! A file of before the strategies had names was matched channel by channel.
  return former ? points : withOwnStrategies(own.strategies, points);
};

// ! A setting this version does not have is left out: the core refuses one it does not know.
const dropsRead = (
  own: AccountSettingsType["drops"],
  file: Partial<AccountSettingsType["drops"]>,
): AccountSettingsType["drops"] => ({
  ...own,
  ...Object.fromEntries(Object.entries(file).filter(([key]) => key in own)),
});

// ! What a file does not hold, a part left out or a setting added since, stays the account's own.
const imported = (
  account: ChannelOwnerType,
  entry: SettingsFileEntryType,
  fresh: NewOnesType,
): AccountSettingsType => {
  const own = jsonCopy(account.settings);
  const file = withoutOwnData(entry.settings);
  const points = pointsRead(account, file.channel_points ?? {}, fresh);
  const farm = {
    ...own.farm,
    ...file.farm,
    masters: { ...own.farm.masters, ...file.farm?.masters },
    rows: withOwnRows(own.farm.rows, file.farm?.rows ?? []),
  };

  return {
    ...own,
    ...file,
    ...(file.drops && { drops: dropsRead(own.drops, file.drops) }),
    channel_points: points,
    farm,
    exclusions: { ...own.exclusions, ...file.exclusions },
  };
};

const sameSettings = (a: AccountSettingsType, b: AccountSettingsType): boolean => {
  const [left, right] = [jsonCopy(a), jsonCopy(b)];

  fromElsewhere(left);
  fromElsewhere(right);

  return sameValue(left, right);
};

type ReadFileType =
  | { problem: UnusableFileProblem }
  | { problem: null; version: number; file: Record<string, unknown> };

const readFile = (text: string): ReadFileType => {
  let parsed: unknown;

  try {
    parsed = JSON.parse(text);
  } catch (e: unknown) {
    // ! Cut short on its way, it still says whose it is.
    return {
      problem: text.includes(coreLimits().accounts_file_kind)
        ? AccountsFileProblem.DAMAGED
        : AccountsFileProblem.NOT_JSON,
    };
  }

  if (!isRecord(parsed) || parsed.kind !== coreLimits().accounts_file_kind) {
    return { problem: AccountsFileProblem.NOT_OURS };
  }

  const { version } = parsed;

  if (typeof version !== "number" || version < CHANNEL_BETS_VERSION) {
    return { problem: AccountsFileProblem.NOT_OURS };
  }

  return version > coreLimits().accounts_file_version
    ? { problem: AccountsFileProblem.NEWER }
    : { problem: null, version, file: parsed };
};

// ! With the accounts' sign-in: only the app opens it (`openAccountsFile`), as it may be protected.
// Older apps know no such version and refuse the file whole.
export const holdsSignIns = (text: string): boolean => {
  const read = readFile(text);

  return read.problem === null && read.version === coreLimits().accounts_file_version;
};

// ! What an account holds once a file's settings are in.
const settingsWith = (
  account: ChannelOwnerType,
  entry: SettingsFileEntryType,
  fresh: NewOnesType,
): AccountSettingsType => {
  const settings = imported(account, entry, fresh);

  if (entry.settings.channel_points) {
    fromElsewhere(settings);
  }

  return settings;
};

// ! The file as the app opened it, each account to the one of the same id: `null` when its settings
// are damaged. `newAccount`: what one not here yet starts with.
export const planAccountsImport = (
  accounts: unknown,
  signIns: FileSignInType[],
  newAccount: AccountSettingsType,
  accountsHere: AccountSnapshotType[],
  fresh: NewOnesType,
): AccountsImportPlanType | null => {
  const entries = entriesIn({ accounts });

  if (!entries) {
    return null;
  }

  return {
    parts: partsIn(entries),
    rows: signIns.map((signIn) => {
      const here = accountsHere.find((a) => a.id === signIn.id) ?? null;
      const account = here ?? { id: signIn.id, login: signIn.login, settings: newAccount };
      const entry = entries.find(({ login }) => login === signIn.login);
      const settings = entry ? settingsWith(account, entry, fresh) : account.settings;

      return { signIn, here, settings, changes: !sameSettings(account.settings, settings) };
    }),
  };
};

// ! One account in the file goes to every target; several go each to the target of its login.
export const planSettingsImport = (
  text: string,
  targets: AccountSnapshotType[],
  fresh: NewOnesType,
): SettingsImportPlanType => {
  const read = readFile(text);

  if (read.problem !== null) {
    return read;
  }

  const entries = entriesIn(read.file);

  if (!entries) {
    return { problem: AccountsFileProblem.DAMAGED };
  }

  const pairs =
    entries.length === 1
      ? targets.map((account) => ({ account, entry: entries[0] }))
      : entries.flatMap((entry) => {
          const account = targets.find((a) => a.login === entry.login);

          return account ? [{ account, entry }] : [];
        });

  return {
    problem: null,
    parts: partsIn(entries),
    rows: pairs.map(({ account, entry }) => {
      const settings = settingsWith(account, entry, fresh);
      const listed = entry.settings.channel_points?.streamers ?? [];

      return {
        account,
        source: entry.display_name,
        named: entry.login === account.login,
        settings,
        changes: !sameSettings(account.settings, settings),
        ownLeftOut: addable(account, listed).length < listed.length,
      };
    }),
    skipped:
      entries.length === 1
        ? []
        : entries
            .filter((entry) => !targets.some((a) => a.login === entry.login))
            .map((entry) => entry.display_name),
  };
};
