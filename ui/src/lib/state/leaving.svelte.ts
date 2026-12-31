import { app } from "./app.svelte";
import { overlay } from "./overlay.svelte";

// ! Leaving a page whose changes wait for « Save » and would be lost with it: `go` runs once the
// user agrees. `asked` counts the attempts: the page's bar calls for attention at each.
export const leaving = $state({ asked: 0, go: null as (() => void) | null });

export const callAttention = (): void => {
  leaving.asked += 1;
};

export const leaveThen = (go: () => void): void => {
  if (!overlay.lost) {
    go();

    return;
  }

  leaving.go = go;
  callAttention();
};

// ! Back on the page, its bar in view.
export const stay = (): void => {
  leaving.go = null;
  app.navDrawer = false;
  callAttention();
};

export const leave = (): void => {
  const { go } = leaving;

  leaving.go = null;
  overlay.lost = false;
  go?.();
};
