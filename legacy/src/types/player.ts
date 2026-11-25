export interface Image {
  url: string;
  width: number | null;
  height: number | null;
}

export interface Album {
  name: string;
  images: Image[];
}

export interface Artist {
  name: string;
}

export interface Track {
  id: string | null;
  name: string;
  artists: Artist[];
  album: Album;
  duration_ms: number;
  uri: string;
  is_local: boolean;
}

export interface Device {
  id: string | null;
  is_active: boolean;
  is_private_session: boolean;
  is_restricted: boolean;
  name: string;
  device_type: string;
  volume_percent: number | null;
}

export interface PlaybackState {
  device: Device;
  repeat_state: "off" | "track" | "context" | string;
  shuffle_state: boolean;
  timestamp: number;
  progress_ms: number | null;
  is_playing: boolean;
  item: Track | null;
  currently_playing_type: string;
}

export type PlayerEvent =
  | { type: "playing"; state: PlaybackState }
  | { type: "idle" }
  | { type: "error"; message: string };
