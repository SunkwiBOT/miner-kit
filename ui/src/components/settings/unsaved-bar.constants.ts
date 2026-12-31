import { BarPhase } from "../ui/floating-bar.constants";

export enum UnsavedWords {
  ASKED = "ASKED",
  FAILED = "FAILED",
  SAVED = "SAVED",
  UNSAVED = "UNSAVED",
}

// ! What the bar says besides « Unsaved changes ».
export const PHASE_WORDS: Partial<Record<BarPhase, UnsavedWords>> = {
  [BarPhase.ASKED]: UnsavedWords.ASKED,
  [BarPhase.FAILED]: UnsavedWords.FAILED,
  [BarPhase.SAVED]: UnsavedWords.SAVED,
};
