import { useEffect, useRef } from 'react';

/**
 * The Android app's bridge (MainActivity.Bridge in gen/android): present only inside the
 * Android app, so every call is a no-op on the desktop and in a browser.
 */
interface VogaAndroid {
  /** "top,bottom": where the status bar and the navigation bar cover the page, in CSS px. */
  insets(): string;
  /** Light icons on the system bars (dark theme) or dark ones (light theme). */
  setDarkBars(dark: boolean): void;
  notificationsAllowed(): boolean;
  /** Android's permission dialog, or the app's notification settings once it no longer shows. */
  askNotifications(): void;
}

export function android(): VogaAndroid | null {
  if (typeof window === 'undefined') return null;
  return ((window as unknown as { VogaAndroid?: VogaAndroid }).VogaAndroid) ?? null;
}

/** A menu or a select's list open over the page (Radix): back closes it first. */
const MENU = '[role="menu"][data-state="open"], [role="listbox"][data-state="open"]';
/** A dialog or a sheet (the drawer) open over the page. */
const DIALOG = '[role="dialog"][data-state="open"], [role="alertdialog"][data-state="open"]';

/** The screens' own ways back (a wizard's previous step), the newest last. */
const backHandlers: Array<() => void> = [];

/**
 * While `back` is set, Android's back runs it, as the screen's arrow at the top does, before a
 * dialog closes or the page is left (a wizard: the previous step).
 */
export function useAndroidBack(back: (() => void) | null) {
  const current = useRef(back);
  current.current = back;
  const active = back !== null;
  useEffect(() => {
    if (!active) return;
    const run = () => current.current?.();
    backHandlers.push(run);
    return () => {
      const index = backHandlers.lastIndexOf(run);
      if (index >= 0) backHandlers.splice(index, 1);
    };
  }, [active]);
}

const escape = () => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));

/**
 * Android's back (MainActivity asks window.__vogaBack first), as an Android app's: an open menu
 * closes, then the screen's own way back runs (useAndroidBack), then an open dialog or the drawer
 * closes (Escape: Radix closes its top layer). False lets the WebView go back a page.
 */
export function installBack() {
  if (!android()) return;
  (window as unknown as { __vogaBack?: () => boolean }).__vogaBack = () => {
    if (document.querySelector(MENU)) {
      escape();
      return true;
    }
    const handler = backHandlers[backHandlers.length - 1];
    if (handler) {
      handler();
      return true;
    }
    if (document.querySelector(DIALOG)) {
      escape();
      return true;
    }
    return false;
  };
}

/** Applies the bars' insets as --inset-top / --inset-bottom (Android also pushes them when they change). */
export function applyInsets() {
  const bridge = android();
  if (!bridge) return;
  try {
    const [top, bottom] = bridge.insets().split(',').map(Number);
    const style = document.documentElement.style;
    style.setProperty('--inset-top', `${top || 0}px`);
    style.setProperty('--inset-bottom', `${bottom || 0}px`);
  } catch {
    // An older app without the bridge's insets: the page keeps the CSS defaults
  }
}
