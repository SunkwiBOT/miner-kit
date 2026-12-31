import { LAP_FADE_MS, LAP_MS } from "./floating-bar.constants";

// ! The content is laid out at its new size already; the frame behind it goes there from where it is.
export const followSize = (
  bar: HTMLElement,
  content: HTMLElement,
  onheight: (height: number) => void,
): (() => void) => {
  const measure = (): void => {
    const height = content.offsetHeight;
    // ! Even: centred, its edges stay on whole pixels.
    const width = 2 * Math.ceil(content.offsetWidth / 2);

    for (const [property, value] of [
      ["height", height],
      ["width", width],
    ] as const) {
      bar.style.setProperty(`--save-bar-content-${property}`, `${value}px`);
      bar.style.setProperty(`--save-bar-${property}`, `${value}px`);
    }

    onheight(height);
  };

  // ! Its first size is no change of size.
  bar.style.transitionProperty = "none";
  measure();
  bar.getBoundingClientRect();
  bar.style.removeProperty("transition-property");

  const observer = new ResizeObserver(measure);

  observer.observe(content);

  return () => observer.disconnect();
};

// ! The corners in turn, at one speed along the long sides and the short ones.
const lapFrames = (width: number, height: number): Keyframe[] => {
  const side = width / (width + height) / 2;

  return [
    { offset: 0, transform: "translate(0, 0)" },
    { offset: side, transform: "translate(100%, 0)" },
    { offset: 0.5, transform: "translate(100%, 100%)" },
    { offset: 0.5 + side, transform: "translate(0, 100%)" },
    { offset: 1, transform: "translate(0, 0)" },
  ];
};

// ! Turns once as the bar opens, twice when the user tries to leave, and as long as it saves.
export const turnLight = (frame: HTMLElement, pace: keyof typeof LAP_MS): (() => void) => {
  const duration = LAP_MS[pace];
  const iterations = { ASKED: 2, OPEN: 1, SAVING: Infinity }[pace];
  const laps = [...frame.querySelectorAll('[data-bar="light"] > span')].map((light) =>
    light.animate(lapFrames(frame.offsetWidth, frame.offsetHeight), { duration, iterations }),
  );

  const fade = (): void => {
    delete frame.dataset.turning;
  };

  const timer = Number.isFinite(iterations)
    ? setTimeout(fade, duration * iterations - LAP_FADE_MS)
    : undefined;

  frame.dataset.turning = "";

  return () => {
    clearTimeout(timer);
    fade();
    setTimeout(() => {
      for (const lap of laps) {
        lap.cancel();
      }
    }, LAP_FADE_MS);
  };
};

// ! It lifts a little when the user tries to leave.
export const lift = (bar: HTMLElement): void => {
  bar.animate(
    [
      { transform: "none" },
      { easing: "ease-in-out", offset: 0.35, transform: "translateY(-7px)" },
      { transform: "none" },
    ],
    { duration: 480, easing: "ease-out" },
  );
};
