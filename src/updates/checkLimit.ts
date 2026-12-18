const ONE_HOUR = 60 * 60 * 1000;
export const CHECKS_PER_HOUR = 20;

/** Leaves out times in the future, in case the clock was changed. */
export function keepLastHour(checkTimes: number[], now: number) {
  return checkTimes.filter((checkTime) => checkTime <= now && now - checkTime < ONE_HOUR);
}

export function canCheckAgain(checkTimes: number[], now: number) {
  return keepLastHour(checkTimes, now).length < CHECKS_PER_HOUR;
}
