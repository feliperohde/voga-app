'use client';

import React, { createContext, useContext, useEffect, useState } from 'react';
import { usePathname, useRouter } from 'next/navigation';
import { MoreVertical, Settings } from 'lucide-react';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { useSidebarShown } from '@/components/Sidebar';
import { useInvestigation } from '@/contexts/InvestigationContext';
import { useI18n } from '@/i18n';
import { navPages } from '@/lib/nav';
import { cn } from '@/lib/utils';

/** The phone's top bar (below md): 64 px, like Android's top app bar. */
export const MOBILE_BAR_HEIGHT = 64;

interface MobileTopBarValue {
  /** Where PageHeader portals the page's way up, its title and its actions. */
  slot: HTMLElement | null;
  setSlot: (element: HTMLElement | null) => void;
}

const MobileTopBarContext = createContext<MobileTopBarValue>({ slot: null, setSlot: () => {} });

export function MobileTopBarProvider({ children }: { children: React.ReactNode }) {
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  return <MobileTopBarContext.Provider value={{ slot, setSlot }}>{children}</MobileTopBarContext.Provider>;
}

export const useMobileTopBar = () => useContext(MobileTopBarContext);

/** Every page but Home has the bar on a narrow screen; Home keeps its own header. */
export function useMobileTopBarShown(): boolean {
  return (usePathname() ?? '/') !== '/';
}

/**
 * Where a page's up arrow leads (Android's Up: the screen above it, never out of the app): from
 * what is open's overview (a city, an investigation) to Home, from its other pages (Sources,
 * Documents…) to that overview, from a page opened from Home to Home.
 */
export function useUpHref(): string {
  const pathname = usePathname() ?? '/';
  const open = useSidebarShown();
  const { context, scope } = useInvestigation();
  if (!open || !context) return '/';
  const overview = navPages(context, scope)[0]?.href;
  if (!overview) return '/';
  return pathname === overview.split('?')[0] ? '/' : overview;
}

/**
 * A narrow screen's top bar, under Android's status bar, as Android's top app bar: the page's
 * way up and title (from PageHeader), and, while a city or an investigation is open, its other
 * pages in the overflow menu (⋮). A line under it appears once the page scrolls.
 */
export function MobileTopBar() {
  const { t } = useI18n();
  const router = useRouter();
  const pathname = usePathname() ?? '/';
  const shown = useMobileTopBarShown();
  const open = useSidebarShown();
  const { context, scope } = useInvestigation();
  const { setSlot } = useMobileTopBar();
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    if (!shown) return;
    const onScroll = (event: Event) => {
      const target = event.target;
      if (target instanceof HTMLElement && target.closest('main')) setScrolled(target.scrollTop > 0);
    };
    document.addEventListener('scroll', onScroll, { capture: true, passive: true });
    return () => document.removeEventListener('scroll', onScroll, { capture: true });
  }, [shown]);
  useEffect(() => setScrolled(false), [pathname]);

  if (!shown) return null;
  const pages = open && context ? navPages(context, scope).filter(page => page.href.split('?')[0] !== pathname) : [];
  return (
    <header
      className={cn(
        'fixed inset-x-0 top-0 z-20 flex items-center gap-1 bg-background px-1 pt-[var(--inset-top)] transition-colors md:hidden',
        scrolled ? 'border-b border-gray-200 bg-gray-50' : 'border-b border-transparent',
      )}
      style={{ height: `calc(${MOBILE_BAR_HEIGHT}px + var(--inset-top))` }}
    >
      {/* PageHeader fills this: the up arrow, the title and the page's own actions */}
      <div ref={setSlot} className="flex min-w-0 flex-1 items-center gap-1" />
      {pages.length > 0 && (
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <button className="flex h-12 w-12 flex-shrink-0 items-center justify-center rounded-full text-gray-800" aria-label={t('common.moreOptions')}>
              <MoreVertical className="h-6 w-6" />
            </button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="min-w-[12rem]">
            {pages.map(page => (
              <DropdownMenuItem key={page.href} onSelect={() => router.push(page.href)}>
                <page.icon /> {t(page.label)}
              </DropdownMenuItem>
            ))}
            {pathname !== '/settings' && (
              <>
                <DropdownMenuSeparator />
                <DropdownMenuItem onSelect={() => router.push('/settings')}>
                  <Settings /> {t('nav.settings')}
                </DropdownMenuItem>
              </>
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      )}
    </header>
  );
}
