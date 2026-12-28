export enum LockKind {
  DASHBOARD = "DASHBOARD",
  VAULT = "VAULT",
}

export const CONNECTION_LOST_GRACE_MS = 2_000;

export const PAGE_CONTENT_ID = "content";

// ! What the top bar says shorter, step after step, while all of it does not fit on its line: the
// language as its code, what an account farms as icons, one then all, then its state, then the page's name left out.
// On the narrowest windows the last controls take a second line, before a name is cut.
export enum Tight {
  NONE,
  LANGUAGE,
  ONE_FARMED,
  FARMED,
  STATE,
  SECTION,
  SECOND_LINE,
}
