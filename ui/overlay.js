// ! The shared dashboard is one tree laid over the app's own: a file of the app's
// `ui/src` wins over the kit's file at the same path, and every `$lib/…` or
// relative import, from either tree, is looked up in the app first, then in the
// kit. A shared component thus reaches the app's own icons, texts and API.

import { existsSync, readFileSync, statSync, watch } from "node:fs";
import nodePath from "node:path";

const EXTENSIONS = ["", ".ts", ".js", ".svelte", ".svelte.ts", "/index.ts", "/index.js"];
const LIB = "$lib";
const ROOT_SRC = "/src/";

const fileExists = (file) => existsSync(file) && statSync(file).isFile();

// ! `roots`: the app's `ui/src` first, then the kit's. `path` is the system's path module (a
// Windows one joins with `\`); every id handed back to Vite is `/`-separated, as Vite and its
// plugins key modules: a Svelte component resolved to a `\` id never finds its own styles.
export const overlay = (roots, { path = nodePath, isFile = fileExists } = {}) => {
  const { dirname, join, relative, sep } = path;
  const viteId = (file) => file.split(sep).join("/");

  const inside = (root, file) => {
    const rest = relative(root, file);

    return rest !== "" && !rest.startsWith("..") && !path.isAbsolute(rest) ? rest : null;
  };

  const logical = (spec, importer) => {
    if (spec === LIB || spec.startsWith(`${LIB}/`)) {
      return join("lib", spec.slice(LIB.length));
    }

    // ! The page's own entry (`index.html`'s `/src/main.ts`), named from the app's `ui/` root.
    if (spec.startsWith(ROOT_SRC)) {
      return spec.slice(ROOT_SRC.length);
    }

    if (!importer || !(spec.startsWith("./") || spec.startsWith("../"))) {
      return null;
    }

    // ! From either tree, or from outside both (a test naming the app's file).
    const target = join(dirname(importer), spec);

    return roots.map((root) => inside(root, target)).find((rest) => rest !== null) ?? null;
  };

  const resolve = (spec, importer) => {
    const [file, query] = spec.split("?", 2);
    const wanted = logical(file, importer?.split("?", 1)[0]);

    if (wanted === null) {
      return null;
    }

    // ! `./utils.js` names the `./utils.ts` source, as TypeScript lets it.
    const stems = wanted.endsWith(".js") ? [wanted, wanted.slice(0, -".js".length)] : [wanted];

    for (const root of roots) {
      for (const stem of stems) {
        for (const extension of EXTENSIONS) {
          const candidate = join(root, stem + extension);

          if (isFile(candidate)) {
            const id = viteId(candidate);

            return query === undefined ? id : `${id}?${query}`;
          }
        }
      }
    }

    return null;
  };

  return { resolve };
};

const kitIn = (lockfile) =>
  JSON.parse(readFileSync(lockfile, "utf8")).packages["node_modules/miner-kit"]?.integrity;

export const uiOverlay = (roots) => {
  const { resolve } = overlay(roots);
  const app = nodePath.join(roots[0], "..", "..");

  return {
    name: "miner-kit-ui-overlay",
    enforce: "pre",
    // ! Another commit checked out names another kit in `package-lock.json` and leaves
    // `node_modules` as it was: the dashboard would be built with the wrong half of the pair.
    buildStart() {
      const installed = nodePath.join(app, "node_modules", ".package-lock.json");

      if (kitIn(nodePath.join(app, "package-lock.json")) !== kitIn(installed)) {
        this.error("node_modules holds another miner-kit than package-lock.json names: run npm ci");
      }
    },
    resolveId(spec, importer) {
      return resolve(spec, importer);
    },
    // ! Vite watches nothing under `node_modules`, where npm installs the kit: a kit file changed
    // there while `npm run dev` runs is announced here, and the page follows it like the app's own.
    configureServer({ watcher }) {
      for (const root of roots.filter((dir) => dir.includes("node_modules"))) {
        watch(root, { recursive: true, persistent: false }, (_event, file) => {
          watcher.emit("change", nodePath.join(root, file));
        });
      }
    },
  };
};
