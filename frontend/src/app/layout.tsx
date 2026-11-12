'use client';

import '@fontsource-variable/source-sans-3';
import './globals.css';
import 'sonner/dist/styles.css';
import { Toaster } from 'sonner';
import { Sidebar } from '@/components/Sidebar';
import { MainContent } from '@/components/MainContent';
import { TooltipProvider } from '@/components/ui/tooltip';
import { ConfirmProvider } from '@/components/ui/confirm-dialog';
import { UpdateProvider } from '@/components/UpdateProvider';
import { ThemeProvider, useTheme } from '@/contexts/ThemeContext';
import { InvestigationProvider } from '@/contexts/InvestigationContext';
import { I18nProvider } from '@/i18n';
import { IS_ANDROID } from '@/lib/utils';
import { MobileTopBar, MobileTopBarProvider } from '@/components/MobileTopBar';

/**
 * Runs before first paint: applies the saved (or system) theme so dark mode doesn't
 * flash light, and marks the macOS window, which is translucent with no title bar
 * (tauri.macos.conf.json), so the page draws as a panel over the native material,
 * opaque if the user turned transparency off (Settings › Appearance).
 */
const THEME_BOOTSTRAP = `try{var d=document.documentElement,t=localStorage.getItem('app-theme');if(t==='neon')d.classList.add('dark','theme-neon');else if(t==='dark'||(t!=='light'&&matchMedia('(prefers-color-scheme: dark)').matches))d.classList.add('dark');if(window.__TAURI_INTERNALS__&&/Mac/.test(navigator.platform))d.classList.add('vibrancy');if(localStorage.getItem('app-transparency')==='off')d.classList.add('opaque')}catch(e){}`;

function Toasts() {
  const { appearance } = useTheme();
  // Android: Material's snackbar (inverse surface, at the bottom, clear of the navigation bar)
  if (IS_ANDROID) {
    return (
      <Toaster
        position="bottom-center"
        theme={appearance}
        mobileOffset={{ bottom: 'calc(16px + var(--inset-bottom))' }}
        toastOptions={{ unstyled: true, classNames: { toast: 'flex w-full items-center gap-3 rounded bg-gray-900 px-4 py-3 text-sm text-white shadow-lg', description: 'text-gray-300', actionButton: 'ml-auto font-medium text-blue-300' } }}
      />
    );
  }
  return <Toaster position="bottom-right" theme={appearance} richColors closeButton mobileOffset={{ bottom: 'calc(16px + var(--inset-bottom))' }} />;
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    // html.android: the `android:` Tailwind variant and the Android rules in globals.css
    <html lang="pt-BR" className={IS_ANDROID ? 'android' : undefined} suppressHydrationWarning>
      <head>
        <title>Voga</title>
        <script dangerouslySetInnerHTML={{ __html: THEME_BOOTSTRAP }} />
      </head>
      <body className="font-sans antialiased">
        <ThemeProvider>
          <I18nProvider>
            <TooltipProvider>
              <ConfirmProvider>
                <UpdateProvider>
                  <InvestigationProvider>
                    <MobileTopBarProvider>
                      <div className="flex">
                        <Sidebar />
                        <MobileTopBar />
                        <MainContent>{children}</MainContent>
                      </div>
                    </MobileTopBarProvider>
                  </InvestigationProvider>
                  <Toasts />
                </UpdateProvider>
              </ConfirmProvider>
            </TooltipProvider>
          </I18nProvider>
        </ThemeProvider>
      </body>
    </html>
  );
}
