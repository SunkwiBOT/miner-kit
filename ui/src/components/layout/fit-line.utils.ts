import { flushSync } from "svelte";

// ! Whether something on the line is cut or pushed out: the texts marked `truncate` are the only ones
// that may give way.
const cut = (line: HTMLElement): boolean =>
  line.scrollWidth > line.clientWidth ||
  [...line.querySelectorAll<HTMLElement>(".truncate")].some(
    (text) => text.scrollWidth > text.clientWidth,
  );

// ! Keeps a line on one line: `show` draws it a little tighter at each step, from 0 to `last`, until
// all of it fits. Again whenever its width or what it says changes, before the page is painted.
export const fitLine =
  (last: number, show: (step: number) => void) =>
  (line: HTMLElement): (() => void) => {
    const said = new MutationObserver(() => fit());

    const fit = (): void => {
      for (let step = 0; step <= last; step += 1) {
        flushSync(() => show(step));

        if (!cut(line)) {
          break;
        }
      }

      // ! The steps' own changes are no news.
      said.takeRecords();
    };

    const resized = new ResizeObserver(() => fit());

    resized.observe(line);
    said.observe(line, { childList: true, subtree: true, characterData: true });
    // ! A font's part is fetched when a letter first needs it: the same words then change width.
    document.fonts.addEventListener("loadingdone", fit);

    return () => {
      resized.disconnect();
      said.disconnect();
      document.fonts.removeEventListener("loadingdone", fit);
    };
  };
