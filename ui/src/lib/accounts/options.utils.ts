import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { STREAMER_OPTION_ACCESS, StreamerOption } from "../../platform/streamer-options";

export const STREAMER_OPTIONS = Object.values(StreamerOption);

export const mixedOptions = (streamers: StreamerSettingsType[]): StreamerOption[] =>
  STREAMER_OPTIONS.filter((option) => {
    const values = new Set(
      streamers.map((streamer) => STREAMER_OPTION_ACCESS[option].read(streamer)),
    );

    return values.size > 1;
  });

export const differingOptions = (
  a: StreamerSettingsType,
  b: StreamerSettingsType,
  among: StreamerOption[],
): StreamerOption[] =>
  among.filter(
    (option) => STREAMER_OPTION_ACCESS[option].read(a) !== STREAMER_OPTION_ACCESS[option].read(b),
  );

export const copyOptions = (
  from: StreamerSettingsType,
  to: StreamerSettingsType,
  options: StreamerOption[],
): void => {
  for (const option of options) {
    STREAMER_OPTION_ACCESS[option].copy(from, to);
  }
};
