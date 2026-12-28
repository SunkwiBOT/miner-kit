// ! What a dashboard build says of itself: its version (`__APP_VERSION__`) and where its source is
// (`__SOURCE_REF__`). The version is the app's own `package.json`, except for the demo, which shows
// the latest published release (the release workflow writes the real version only into the tagged
// commit, never merged back), read from the repo's own tags instead of a hand-copied number; an app
// with no release yet shows its `package.json` there too.
import { execFileSync } from "node:child_process";
import { readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";

const DEMO_MODE = "demo";
// ! GitHub's name for a repository's main branch, whatever it is called.
const MAIN_BRANCH = "HEAD";

const packageVersion = (repoRoot) =>
  JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")).version;

const latestReleaseVersion = (repoRoot) => {
  try {
    execFileSync("git", ["fetch", "--tags", "--quiet"], { cwd: repoRoot, stdio: "ignore" });
  } catch {
    // ! Offline or no remote: fall through to whatever tags are already local.
  }

  try {
    const latest = execFileSync("git", ["tag", "--list", "v*", "--sort=-v:refname"], {
      cwd: repoRoot,
      encoding: "utf8",
    })
      .split("\n")
      .map((line) => line.trim())
      .find(Boolean);

    return latest?.replace(/^v/, "");
  } catch {
    return undefined;
  }
};

const releaseTag = (version) => `v${version}`;

const git = (repoRoot, ...args) => {
  try {
    return execFileSync("git", args, {
      cwd: repoRoot,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
  } catch {
    return undefined;
  }
};

// ! An archive unpacked inside another repository has no commit of its own.
const headCommit = (repoRoot) => {
  const top = git(repoRoot, "rev-parse", "--show-toplevel");

  return top && realpathSync(top) === realpathSync(repoRoot)
    ? git(repoRoot, "rev-parse", "HEAD")
    : undefined;
};

// ! The release's tag, else the commit, else, where git is not there to tell (an image, an
// archive), the version alone says whether this is a release.
const sourceRef = (repoRoot, unreleasedVersion) => {
  const version = packageVersion(repoRoot);
  const tag = releaseTag(version);
  const commit = headCommit(repoRoot);

  if (commit) {
    return commit === git(repoRoot, "rev-parse", "--verify", `${tag}^{commit}`) ? tag : commit;
  }

  return version === unreleasedVersion ? MAIN_BRANCH : tag;
};

// ! `unreleasedVersion`: the one every commit but a release's declares, the core's `UNRELEASED_VERSION`.
export const buildDefines = (repoRoot, mode, unreleasedVersion) => {
  const shown = mode === DEMO_MODE ? latestReleaseVersion(repoRoot) : undefined;

  return {
    __APP_VERSION__: JSON.stringify(shown ?? packageVersion(repoRoot)),
    __SOURCE_REF__: JSON.stringify(shown ? releaseTag(shown) : sourceRef(repoRoot, unreleasedVersion)),
  };
};
