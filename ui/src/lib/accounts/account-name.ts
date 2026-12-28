import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";

// ! What an account is called everywhere in the app: the user's nickname for it, else the name the
// platform gives it.
export const accountName = (
  account: Pick<AccountSnapshotType, "display_name" | "nickname">,
): string => account.nickname ?? account.display_name;

// ! Its picture everywhere in the app: the one the user chose, else the platform's.
export const accountPicture = (
  account: Pick<AccountSnapshotType, "avatar_url" | "chosen_avatar">,
): string | undefined => account.chosen_avatar?.image ?? account.avatar_url;

// ! Every name a search finds it by.
export const accountNames = (
  account: Pick<AccountSnapshotType, "display_name" | "nickname" | "login">,
): string[] => [accountName(account), account.display_name, account.login];
