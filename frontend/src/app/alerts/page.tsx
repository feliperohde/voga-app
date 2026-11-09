'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { AlertTriangle, CalendarClock, ChevronRight, FilePlus2, FileSignature, Gavel, type LucideIcon } from 'lucide-react';
import { PageHeader } from '@/components/PageHeader';
import { ThinkingOrb } from '@/components/ThinkingOrb';
import { useInvestigation } from '@/contexts/InvestigationContext';
import { formatAgo, useI18n } from '@/i18n';
import { type Alert, spendingService } from '@/services/spendingService';

const ICON: Record<Alert['kind'], LucideIcon> = { contract: FilePlus2, purchase: Gavel, term: FileSignature, ending: CalendarClock, signal: AlertTriangle };

/** What changed in the money followed: the cities' alerts, newest first. Opening the page sees them. */
export default function AlertsPage() {
  const { t, locale } = useI18n();
  const router = useRouter();
  const { open } = useInvestigation();
  const [alerts, setAlerts] = useState<Alert[] | null>(null);

  useEffect(() => {
    spendingService
      .alerts()
      .then(found => {
        setAlerts(found);
        if (found.some(a => !a.seenAt)) spendingService.markAlertsSeen().catch(() => {});
      })
      .catch(error => console.error('Failed to load the alerts:', error));
  }, []);

  const openAlert = (alert: Alert) => {
    if (!alert.spendingId) return;
    open({ kind: 'investigation', ids: [alert.investigationId] });
    router.push(`/record?id=${encodeURIComponent(alert.spendingId)}`);
  };

  return (
    <div>
      <PageHeader title={t('alerts.title')} />
      <div className="mx-auto max-w-3xl space-y-4 px-4 py-6 sm:px-8">
        <p className="text-sm text-gray-600">{t('alerts.help')}</p>
        {alerts === null ? (
          <div className="flex justify-center py-12">
            <ThinkingOrb variant="working" size={24} />
          </div>
        ) : alerts.length === 0 ? (
          <p className="rounded-lg border border-gray-200 bg-gray-50 p-4 text-sm text-gray-700">{t('alerts.none')}</p>
        ) : (
          <ul className="divide-y divide-gray-100 overflow-hidden rounded-lg border border-gray-200 bg-white shadow-sm">
            {alerts.map(alert => {
              const Icon = ICON[alert.kind] ?? AlertTriangle;
              return (
                <li key={alert.id}>
                  <button onClick={() => openAlert(alert)} className={`flex w-full gap-3 px-4 py-3 text-left hover:bg-gray-50 ${alert.seenAt ? '' : 'bg-blue-50/50'}`}>
                    <Icon className={`mt-0.5 h-4 w-4 flex-shrink-0 ${alert.kind === 'signal' ? 'text-amber-600' : 'text-gray-500'}`} />
                    <span className="min-w-0 flex-1">
                      <span className="block text-xs text-gray-500">
                        {alert.investigation} · {formatAgo(locale, alert.createdAt)}
                      </span>
                      <span className="block text-sm font-medium text-gray-900">{alert.title}</span>
                      <span className="line-clamp-2 block text-xs text-gray-600">{alert.body}</span>
                    </span>
                    {!alert.seenAt && <span className="mt-1.5 h-2 w-2 flex-shrink-0 rounded-full bg-blue-600" aria-label="●" />}
                    {alert.spendingId && <ChevronRight className="mt-0.5 h-4 w-4 flex-shrink-0 text-gray-400" />}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}
