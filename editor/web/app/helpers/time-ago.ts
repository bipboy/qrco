import parseDate from './parse-date';

/**
 * Returns a localized relative-time string from a timestamp.
 * If set, `limitTo24Hours` uses the short `parseDate` format for values older
 * than a day.
 */
export default function timeAgo(
  timeInSeconds?: number,
  options?: {
    limitTo24Hours?: boolean;
  }
) {
  if (!timeInSeconds) return 'Unknown date';

  let locale = typeof navigator === 'undefined' ? 'en-US' : navigator.language;
  if (typeof window !== 'undefined') {
    try {
      const savedLocale = window.localStorage.getItem('qrco.locale');
      if (savedLocale === 'ru-RU' || savedLocale === 'en-US') {
        locale = savedLocale;
      }
    } catch (error) {
      console.warn('Could not read the saved locale preference:', error);
    }
  }
  const relativeTime = new Intl.RelativeTimeFormat(locale, {
    numeric: 'always',
  });

  const now = Date.now();
  const before = new Date(timeInSeconds).getTime();
  const elapsed = now - before;
  const elapsedSeconds = elapsed / 1000;

  if (elapsedSeconds < 2) {
    return relativeTime.format(-1, 'second');
  }

  if (elapsedSeconds < 60) {
    return relativeTime.format(-Math.floor(elapsedSeconds), 'second');
  }

  const elapsedMinutes = elapsedSeconds / 60;

  if (elapsedMinutes < 2) {
    return relativeTime.format(-1, 'minute');
  }

  if (elapsedMinutes < 60) {
    return relativeTime.format(-Math.floor(elapsedMinutes), 'minute');
  }

  const elapsedHours = elapsedMinutes / 60;

  if (elapsedHours < 2) {
    return relativeTime.format(-1, 'hour');
  }

  if (elapsedHours < 24) {
    return relativeTime.format(-Math.floor(elapsedHours), 'hour');
  }

  if (options?.limitTo24Hours) {
    return parseDate(timeInSeconds * 1000);
  }

  const elapsedDays = elapsedHours / 24;

  if (elapsedDays < 2) {
    return relativeTime.format(-1, 'day');
  }

  if (elapsedDays < 30) {
    return relativeTime.format(-Math.floor(elapsedDays), 'day');
  }

  const elapsedWeeks = elapsedDays / 7;

  if (elapsedWeeks < 2) {
    return relativeTime.format(-1, 'week');
  }

  if (elapsedWeeks < 4) {
    return relativeTime.format(-Math.floor(elapsedWeeks), 'week');
  }

  const elapsedMonths = elapsedWeeks / 4;

  if (elapsedMonths < 2) {
    return relativeTime.format(-1, 'month');
  }

  if (elapsedMonths < 12) {
    return relativeTime.format(-Math.floor(elapsedMonths), 'month');
  }

  const elapsedYears = elapsedMonths / 12;

  if (elapsedYears < 2) {
    return relativeTime.format(-1, 'year');
  }

  return relativeTime.format(-Math.floor(elapsedYears), 'year');
}
