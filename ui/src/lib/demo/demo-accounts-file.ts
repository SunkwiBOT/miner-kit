import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountsFileOpeningType } from "../bindings/AccountsFileOpeningType";
import { AccountsFileProblem } from "../bindings/AccountsFileProblem";
import type { ExportAccountsRequestType } from "../bindings/ExportAccountsRequestType";
import type { FileSignInType } from "../bindings/FileSignInType";
import type { OpenAccountsFileRequestType } from "../bindings/OpenAccountsFileRequestType";
import { randomId } from "../ids.utils";
import { coreLimits } from "../state/limits";

// ! A demo file names what it holds, kept in this page alone: no password typed in the demo, nor
// anything that looks like a sign-in, is ever written on the visitor's disk.
type DemoFileType = { password: string | null; accounts: unknown; signIns: FileSignInType[] };

const files = new Map<string, DemoFileType>();

export const demoExportAccounts = (
  request: ExportAccountsRequestType,
  accounts: AccountSnapshotType[],
): { content: string } => {
  const id = randomId();

  files.set(id, {
    password: request.password,
    accounts: request.accounts,
    signIns: accounts
      .filter((account) => request.account_ids.includes(account.id))
      .map((account) => ({
        id: account.id,
        login: account.login,
        display_name: account.display_name,
        avatar_url: account.avatar_url,
        nickname: account.nickname,
        has_proxy: account.settings.proxy !== "",
      })),
  });

  return {
    content: JSON.stringify({
      kind: coreLimits().accounts_file_kind,
      version: coreLimits().accounts_file_version,
      demo: id,
    }),
  };
};

const demoFile = (content: string): DemoFileType | undefined => {
  const { demo } = JSON.parse(content) as { demo?: string };

  return demo === undefined ? undefined : files.get(demo);
};

export const demoSignIns = (content: string): FileSignInType[] => demoFile(content)?.signIns ?? [];

export const demoOpenAccounts = (
  { content, password }: OpenAccountsFileRequestType,
  newAccount: AccountSettingsType,
): AccountsFileOpeningType<AccountSettingsType> => {
  const file = demoFile(content);

  if (!file) {
    return { status: "REFUSED", problem: AccountsFileProblem.NOT_OURS };
  }

  if (file.password !== null && password !== file.password) {
    return {
      status: "REFUSED",
      problem: password
        ? AccountsFileProblem.WRONG_PASSWORD
        : AccountsFileProblem.PASSWORD_REQUIRED,
    };
  }

  return {
    status: "OPENED",
    accounts: file.accounts,
    sign_ins: file.signIns,
    new_account: newAccount,
  };
};
