// ! The band the toast stack takes at the bottom of the window, in viewport pixels: from `top` down,
// between `left` and `right`.
export type ToastBandType = { top: number; left: number; right: number };

// ! `unsaved`: the page's changes wait for « Save ». `lost`: they go with the page once it is left.
export const overlay = $state({
  bottom: 0,
  unsaved: false,
  lost: false,
  toasts: null as ToastBandType | null,
});

// ! A bar pinned to the window's bottom: the toasts and the menus keep clear of it while it shows.
// `holder`: the still element it rests at the bottom of, the bar itself moving as it opens.
export const holdBottom = (holder: HTMLElement, bar: HTMLElement): (() => void) => {
  const measure = (): void => {
    const under = window.innerHeight - holder.getBoundingClientRect().bottom;

    overlay.bottom = Math.max(0, under + bar.offsetHeight);
  };

  const observer = new ResizeObserver(measure);

  observer.observe(bar);
  window.addEventListener("resize", measure);
  measure();

  return () => {
    observer.disconnect();
    window.removeEventListener("resize", measure);
    overlay.bottom = 0;
  };
};
