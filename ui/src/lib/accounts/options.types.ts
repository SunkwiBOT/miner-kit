import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";

// ! How an app reads and copies one of a streamer's options, for the group edit.
export type OptionAccessType = {
  read: (streamer: StreamerSettingsType) => boolean | number | string | null;
  copy: (from: StreamerSettingsType, to: StreamerSettingsType) => void;
};
