// ! Only the changed fields are replayed: the lists (streamers, games) keep changing underneath.

import { SvelteMap } from "svelte/reactivity";

import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { sameValue } from "../compare.utils";
import { ACCOUNT_FIELDS_TO_OTHERS, offeredToOthers } from "./apply-to-others";
import { accountChange, changed } from "./bulk.svelte";
import { type AccountField, ChangeKind, type Page } from "./state.constants";
import { updateAccountSettings } from "./account-settings.svelte";

export type EditType<T> = (settings: T) => void;

const copyOf = <T>(settings: T): T => $state.snapshot(settings) as T;

export class SettingsEdits<T, F extends string> {
  readonly #changes = new SvelteMap<F, EditType<T>>();

  set(field: F, change: EditType<T>): void {
    this.#changes.set(field, change);
  }

  applied(settings: T): T {
    const copy = copyOf(settings);

    for (const change of this.#changes.values()) {
      change(copy);
    }

    return copy;
  }

  differ(settings: T): boolean {
    if (this.#changes.size === 0) {
      return false;
    }

    return !sameValue(this.applied(settings), $state.snapshot(settings));
  }

  entries(): [F, EditType<T>][] {
    return [...this.#changes.entries()];
  }

  clear(): void {
    this.#changes.clear();
  }

  forget(entries: [F, EditType<T>][]): void {
    for (const [field, change] of entries) {
      if (this.#changes.get(field) === change) {
        this.#changes.delete(field);
      }
    }
  }
}

type AccountEditsType = SettingsEdits<AccountSettingsType, AccountField>;

const accountEdits = new Map<string, AccountEditsType>();

// ! An account's changes waiting for « Save » belong to the page that made them: only that page's
// save bar shows them, another page of the account never does.
export const editsOf = (accountId: string, page: Page): AccountEditsType => {
  const key = `${accountId}:${page}`;
  let edits = accountEdits.get(key);

  if (!edits) {
    edits = new SettingsEdits<AccountSettingsType, AccountField>();
    accountEdits.set(key, edits);
  }

  return edits;
};

// ! Changes waiting on any account's page, shown or not: gone with the dashboard's tab.
export const editsWaiting = (accounts: AccountSnapshotType[]): boolean =>
  accounts.some((account) =>
    [...accountEdits].some(
      ([key, edits]) => key.startsWith(`${account.id}:`) && edits.differ(account.settings),
    ),
  );

export const saveAccountEdits = async (
  account: AccountSnapshotType,
  page: Page,
): Promise<boolean> => {
  const edits = editsOf(account.id, page);
  const entries = edits.entries();
  const saved = await updateAccountSettings(account.id, (settings) => {
    for (const [, change] of entries) {
      change(settings);
    }
  });

  if (!saved) {
    return false;
  }

  edits.forget(entries);

  const shared = entries.filter(([field]) => offeredToOthers(ACCOUNT_FIELDS_TO_OTHERS[field]));

  if (shared.length > 0) {
    changed([account.id], accountChange(ChangeKind.SETTINGS), (settings) => {
      for (const [, change] of shared) {
        change(settings);
      }
    });
  }

  return true;
};
