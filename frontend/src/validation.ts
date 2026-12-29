// The API's input rules, checked in the browser for quick feedback. The server still decides.

export const MAX_TITLE_CHARS = 200;
export const MAX_DESCRIPTION_CHARS = 2000;

// Unicode White_Space, as the backend uses. `String.trim` differs slightly.
const BLANK = /^\p{White_Space}*$/u;

/** Counts Unicode characters, not UTF-16 units, so an emoji counts once. */
export function countChars(text: string): number {
  return [...text].length;
}

export function titleError(title: string): string | undefined {
  if (BLANK.test(title)) return 'Enter a title.';
  if (countChars(title) > MAX_TITLE_CHARS) return `Use at most ${MAX_TITLE_CHARS} characters.`;
  return undefined;
}

export function descriptionError(description: string): string | undefined {
  if (countChars(description) > MAX_DESCRIPTION_CHARS) {
    return `Use at most ${MAX_DESCRIPTION_CHARS} characters.`;
  }
  return undefined;
}
