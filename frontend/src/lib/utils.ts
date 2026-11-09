import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

/** The phone build (scripts/tauri-auto.js android): no live sessions, built-in models or self-update. */
export const IS_ANDROID = process.env.NEXT_PUBLIC_PLATFORM === 'android';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

/** Markdown as plain text: no marks, links or images (excerpts in cards and lists). */
export function plainText(markdown: string): string {
  return markdown
    .replace(/!\[[^\]]*\]\([^)]*\)/g, '')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[#>*_`|]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
}
