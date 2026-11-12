'use client';

import React, { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { SIDEBAR_WIDTH, useSidebarShown } from '@/components/Sidebar';
import { MOBILE_BAR_HEIGHT, useMobileTopBarShown } from '@/components/MobileTopBar';
import { applyInsets, installBack } from '@/lib/android';

/** Height of the band that drags the window, as tall as the TitleBar (h-11). */
const TITLE_BAR_HEIGHT = 44;
/** What keeps its own clicks inside that band: controls and selectable content. */
const NOT_DRAGGABLE =
  'a, button, input, select, textarea, label, summary, [role], [contenteditable], [tabindex]:not([tabindex="-1"]), .select-text, .prose';

export function MainContent({ children }: { children: React.ReactNode }) {
  const sidebar = useSidebarShown();
  // macOS has no title bar: the top of the window works as one, an invisible
  // band over the page that drags the window (double-click zooms it)
  useEffect(() => {
    if (!document.documentElement.classList.contains('vibrancy')) return;
    const onMouseDown = (event: MouseEvent) => {
      const target = event.target as Element;
      if (event.button !== 0 || event.clientY > TITLE_BAR_HEIGHT) return;
      if (target.hasAttribute('data-tauri-drag-region') || target.closest(NOT_DRAGGABLE)) return;
      event.preventDefault();
      const appWindow = getCurrentWindow();
      (event.detail === 2 ? appWindow.toggleMaximize() : appWindow.startDragging()).catch(error =>
        console.error('Failed to move the window:', error),
      );
    };
    document.addEventListener('mousedown', onMouseDown);
    return () => document.removeEventListener('mousedown', onMouseDown);
  }, []);

  const bar = useMobileTopBarShown();
  // Android draws the page under its system bars: their size arrives as --inset-top/--inset-bottom;
  // its back closes an open menu, sheet or dialog before leaving the page
  useEffect(() => {
    applyInsets();
    installBack();
  }, []);

  return (
    // The page fills the window and is opaque, even where the window lets the
    // material through (macOS); only the sidebar shows it
    // On a narrow screen every page but Home sits under a top bar (MobileTopBar), which also
    // covers the status bar, and the sidebar is a drawer; Home's own header does both there
    <main
      className="min-w-0 flex-1 overflow-hidden pt-[var(--bar)] md:ml-[var(--side)] md:pt-0"
      style={{ '--side': `${sidebar ? SIDEBAR_WIDTH : 0}px`, '--bar': bar ? `calc(${MOBILE_BAR_HEIGHT}px + var(--inset-top))` : '0px' } as React.CSSProperties}
    >
      <div className="h-[calc(100vh-var(--bar))] w-full min-w-0 max-w-full overflow-y-auto overflow-x-hidden bg-background pb-[var(--inset-bottom)] md:h-screen">{children}</div>
    </main>
  );
}
