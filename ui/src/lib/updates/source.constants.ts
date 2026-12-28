import { REPO_URL } from "../../platform/platform.constants";

// ! The source of the very build running, not of the latest one: what the AGPL asks to offer everyone
// who uses the app, over a network included.
export const SOURCE_URL = `${REPO_URL}/tree/${__SOURCE_REF__}`;
export const LOCAL_API_DOC_URL = `${REPO_URL}/blob/${__SOURCE_REF__}/docs/LOCAL-API.md`;
