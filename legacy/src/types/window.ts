export interface WindowPosition {
  x: number;
  y: number;
}

export interface WindowSettings {
  position: WindowPosition | null;
  locked: boolean;
  click_through: boolean;
  resizable: boolean;
  size_scale: number;
  hide_on_pause: boolean;
  hide_on_pause_delay_seconds: number;
  launch_with_session: boolean;
}
