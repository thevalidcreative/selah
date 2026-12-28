/** How far the clock of the computer running Selah is ahead of this one. */
let ahead = 0;

/** Follows the clock of the computer running Selah. */
export function setClock(now: number): void {
  ahead = now - Date.now();
}

/**
 * The time on the computer running Selah.
 *
 * Countdowns are timed there, and a tablet can be a minute out.
 */
export function clockNow(): number {
  return Date.now() + ahead;
}
