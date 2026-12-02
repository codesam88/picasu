export interface OpenModalEntry {
  seq: number
  zIndex: number
}

// Shared across every BaseModal instance so topmost detection works for nested
// dialogs. Module-level (not per-component-instance).
export const openModals = new Map<symbol, OpenModalEntry>()
export const stackState = { counter: 0 }
