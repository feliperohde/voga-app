'use client';

import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { InvestigationWizard } from '@/components/InvestigationWizard';
import { useI18n } from '@/i18n';
import { cn } from '@/lib/utils';
import type { InvestigationKind } from '@/services/investigationService';

/** `kind`: a political investigation or an interest, its first step skipped. */
export function NewInvestigationDialog({ open, kind, onOpenChange }: { open: boolean; kind?: InvestigationKind; onOpenChange: (open: boolean) => void }) {
  const { t } = useI18n();
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      {/* Android, on a phone: Material's full-screen dialog (a form with a search), closed by the X
          at the top left or by back */}
      <DialogContent
        className={cn(
          'max-h-[90vh] max-w-2xl overflow-y-auto',
          'android:max-md:left-0 android:max-md:top-0 android:max-md:h-full android:max-md:max-h-none android:max-md:w-full android:max-md:max-w-none android:max-md:translate-x-0 android:max-md:translate-y-0 android:max-md:content-start android:max-md:rounded-none android:max-md:pb-[calc(1.5rem+var(--inset-bottom))] android:max-md:pt-[calc(0.5rem+var(--inset-top))]',
          'android:max-md:data-[state=closed]:slide-out-to-bottom-8 android:max-md:data-[state=closed]:slide-out-to-left-0 android:max-md:data-[state=open]:slide-in-from-bottom-8 android:max-md:data-[state=open]:slide-in-from-left-0',
          'android:max-md:[&_[data-dialog-close]]:left-1 android:max-md:[&_[data-dialog-close]]:right-auto android:max-md:[&_[data-dialog-close]]:top-[calc(0.25rem+var(--inset-top))]',
        )}
      >
        <DialogHeader className="android:max-md:min-h-12 android:max-md:justify-center android:max-md:pl-10 android:max-md:[&>h2]:text-[1.375rem]">
          <DialogTitle>{t(kind === 'interest' ? 'interest.new' : kind === 'spending' ? 'home.newCity' : 'investigation.new')}</DialogTitle>
          {/* A city's wizard explains itself in its one step: the line stays for screen readers */}
          <DialogDescription className={kind === 'spending' ? 'sr-only' : undefined}>{t(kind === 'spending' ? 'home.newCityHelp' : 'investigation.newHelp')}</DialogDescription>
        </DialogHeader>
        {/* A new wizard each time it opens */}
        {open && <InvestigationWizard kind={kind} onDone={() => onOpenChange(false)} />}
      </DialogContent>
    </Dialog>
  );
}
