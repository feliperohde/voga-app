'use client';

import { useRouter } from 'next/navigation';
import { AlertTriangle, ChevronRight } from 'lucide-react';
import { formatDate, useI18n } from '@/i18n';
import { daysBetween, money, moneyShort, percent, type Signal, signalNumber, type Spending } from '@/services/spendingService';

/** A purchase or a contract in a list: what, who, how much and until when; opens its record. */
export function RecordRow({ record }: { record: Spending }) {
  const { t, locale } = useI18n();
  const router = useRouter();
  const day = (iso: string | null) => (iso ? formatDate(locale, iso.slice(0, 10)) : '–');
  const contract = record.kind === 'contract';
  const extended = contract && record.dueAt && record.endsAt && record.endsAt > record.dueAt ? daysBetween(record.dueAt, record.endsAt) : 0;
  const changed = contract && record.planned && record.actual != null && record.actual !== record.planned;
  return (
    <button onClick={() => router.push(`/record?id=${encodeURIComponent(record.id)}`)} className="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-gray-50">
      <div className="min-w-0 flex-1 space-y-1">
        <p className="line-clamp-2 text-sm font-medium text-gray-900">{record.label || '–'}</p>
        <p className="truncate text-xs text-gray-600">
          {contract ? (record.supplier ?? '–') + (record.supplierCnpj ? '' : ` · ${t('city.personSupplier')}`) : [record.modality, record.status].filter(Boolean).join(' · ')}
        </p>
        <p className="truncate text-xs text-gray-500">{record.body}</p>
      </div>
      <div className="flex-shrink-0 text-right">
        <p className="text-sm font-semibold tabular-nums text-gray-900">{moneyShort(contract ? record.actual : (record.actual ?? record.planned))}</p>
        {changed && <p className="text-xs font-medium text-amber-700">{t('record.change', { percent: percent((record.actual ?? 0) - (record.planned ?? 0), record.planned) })}</p>}
        <p className="text-xs text-gray-500">{contract ? t('city.until', { date: day(record.endsAt) }) : day(record.publishedAt)}</p>
        {extended > 0 && <p className="text-xs font-medium text-amber-700">{t('city.extended', { count: extended })}</p>}
      </div>
      <ChevronRight className="h-4 w-4 flex-shrink-0 text-gray-400" />
    </button>
  );
}

/** The budget by função: what was spent (liquidado, solid) and committed (empenhado, light) of what
 * is planned (dotação atualizada, the track). */
export function BudgetBars({ lines }: { lines: Spending[] }) {
  const { t } = useI18n();
  const top = Math.max(1, ...lines.map(l => l.planned ?? 0));
  return (
    <ul className="space-y-3">
      {lines.map(line => {
        const planned = line.planned ?? 0;
        const committed = Number(line.data.committed ?? 0);
        const settled = line.actual ?? 0;
        const width = (value: number) => `${Math.min(100, (value / top) * 100)}%`;
        return (
          <li key={line.id} className="space-y-1">
            <div className="flex items-baseline justify-between gap-3 text-sm">
              <span className="truncate font-medium text-gray-900">{line.label}</span>
              <span className="flex-shrink-0 tabular-nums text-gray-600">
                {t('city.budget.line', { settled: moneyShort(settled), planned: moneyShort(planned) })} · <span className="font-medium text-gray-900">{percent(settled, planned)}</span>
              </span>
            </div>
            <div className="relative h-2.5 overflow-hidden rounded-full bg-gray-100" title={`${money(settled)} / ${money(planned)}`}>
              <div className="absolute inset-y-0 left-0 rounded-full bg-gray-200" style={{ width: width(planned) }} />
              <div className="absolute inset-y-0 left-0 rounded-full bg-blue-200" style={{ width: width(committed) }} />
              <div className="absolute inset-y-0 left-0 rounded-full bg-blue-600" style={{ width: width(settled) }} />
            </div>
          </li>
        );
      })}
    </ul>
  );
}

/** Signals to check, each opening its first record (none when it is `current`). */
export function SignalList({ signals, current }: { signals: Signal[]; current?: string }) {
  const { t, locale } = useI18n();
  const router = useRouter();
  return (
    <ul className="divide-y divide-amber-100">
      {signals.map((signal, i) => {
        const target = signal.spendingIds.find(id => id !== current);
        const text = t(`signal.${signal.code}`, { value: signalNumber(signal.value), threshold: signalNumber(signal.threshold) });
        const content = (
          <>
            <AlertTriangle className="mt-0.5 h-4 w-4 flex-shrink-0 text-amber-600" />
            <span className="min-w-0 flex-1">
              <span className="block text-sm text-gray-900">{text}</span>
              <span className="block truncate text-xs text-gray-600">
                {signal.subject}
                {signal.date && ` · ${formatDate(locale, signal.date.slice(0, 10))}`}
              </span>
            </span>
            {target && <ChevronRight className="mt-0.5 h-4 w-4 flex-shrink-0 text-gray-400" />}
          </>
        );
        return (
          <li key={`${signal.code}-${signal.spendingIds[0] ?? i}`}>
            {target ? (
              <button onClick={() => router.push(`/record?id=${encodeURIComponent(target)}`)} className="flex w-full gap-3 py-2.5 text-left hover:bg-amber-50/60">
                {content}
              </button>
            ) : (
              <div className="flex gap-3 py-2.5">{content}</div>
            )}
          </li>
        );
      })}
    </ul>
  );
}

/** The legend of BudgetBars. */
export function BudgetLegend() {
  const { t } = useI18n();
  const item = (tone: string, label: string) => (
    <span className="flex items-center gap-1.5">
      <span className={`h-2.5 w-2.5 rounded-full ${tone}`} /> {label}
    </span>
  );
  return (
    <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-gray-600">
      {item('bg-blue-600', t('city.budget.settled'))}
      {item('bg-blue-200', t('city.budget.committed'))}
      {item('bg-gray-200', t('city.budget.planned'))}
    </div>
  );
}
