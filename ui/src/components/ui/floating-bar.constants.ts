// ! What a floating bar says and lights (`floating-bar.css`).
export enum BarPhase {
  // ! The user tried to leave with changes the page would lose.
  ASKED = "asked",
  CLOSED = "closed",
  FAILED = "failed",
  OPEN = "open",
  SAVED = "saved",
  SAVING = "saving",
}

// ! The words stay « Save or cancel » this long after the user tried to leave.
export const ASKED_MS = 8000;

// ! « Saved » stays this long, then the bar leaves.
export const SAVED_MS = 1500;

// ! The stylesheet's own exit, and a little more.
export const EXIT_MS = 200;

// ! A little before the leaving words' fade ends: no frame is empty.
export const SWAP_MS = 80;

// ! One turn of the light, and its fade before it stops.
export const LAP_MS = { ASKED: 1100, OPEN: 1700, SAVING: 1800 } as const;
export const LAP_FADE_MS = 300;
