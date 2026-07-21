export interface WindowPosition {
  x: number;
  y: number;
}

export interface WindowSettings {
  position: WindowPosition | null;
  locked: boolean;
  click_through: boolean;
  resizable: boolean;
}
