'use client';

import { useCallback, useEffect, useState } from 'react';
import { AlertTriangle, ArrowRight, Search, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { PageHeader } from '@/components/PageHeader';
import { ThinkingOrb } from '@/components/ThinkingOrb';
import { BudgetBars, BudgetLegend, RecordRow, SignalList } from '@/components/SpendingParts';
import { useInvestigation } from '@/contexts/InvestigationContext';
import { useCollectProgress } from '@/hooks/useCollectProgress';
import { useI18n } from '@/i18n';
import { money, moneyShort, percent, type Spending, type SpendingKind, type SpendingOverview, spendingService, type Supplier } from '@/services/spendingService';

const PAGE = 30;
/** Signals shown before "show all". */
const SIGNALS = 5;
const SEARCH_DELAY_MS = 300;

function Card({ title, help, action, children }: { title?: string; help?: string; action?: React.ReactNode; children: React.ReactNode }) {
  return (
    <section className="space-y-3 rounded-lg border border-gray-200 bg-white p-4 shadow-sm">
      {(title || action) && (
        <div>
          {/* The action shares the title's line; the help runs the card's full width below */}
          <div className="flex items-center justify-between gap-3">
            {title && <h2 className="min-w-0 font-semibold text-gray-900">{title}</h2>}
            {action}
          </div>
          {help && <p className="text-sm text-gray-600">{help}</p>}
        </div>
      )}
      {children}
    </section>
  );
}

function Figure({ value, label, detail }: { value: string; label: string; detail?: string }) {
  return (
    <div className="rounded-lg border border-gray-200 bg-white p-4 shadow-sm">
      <div className="text-2xl font-semibold tabular-nums text-gray-900">{value}</div>
      <div className="text-sm text-gray-500">{label}</div>
      {detail && <div className="mt-1 text-xs text-gray-600">{detail}</div>}
    </div>
  );
}

/** The newest year of the budget, and the bimester it reaches. */
function budgetYears(budget: Spending[]): number[] {
  return [...new Set(budget.map(line => Number(line.data.year ?? line.startedAt?.slice(0, 4))))].filter(Boolean).sort((a, b) => b - a);
}

/** Purchases or contracts, searched and paged; `supplier` narrows to one company's contracts. */
function RecordList({ investigationId, kind, supplier, onClearSupplier, version }: { investigationId: string; kind: SpendingKind; supplier?: Supplier | null; onClearSupplier?: () => void; version: number }) {
  const { t } = useI18n();
  const [query, setQuery] = useState('');
  const [records, setRecords] = useState<Spending[] | null>(null);
  const [more, setMore] = useState(false);

  const load = useCallback(
    async (offset: number) => {
      const page = await spendingService.list(investigationId, kind, { query, supplier: supplier?.cnpj, offset, limit: PAGE });
      setRecords(previous => (offset === 0 ? page : [...(previous ?? []), ...page]));
      setMore(page.length === PAGE);
    },
    [investigationId, kind, query, supplier],
  );

  useEffect(() => {
    const timer = setTimeout(() => load(0).catch(error => console.error('Failed to list the records:', error)), SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  }, [load, version]);

  return (
    <div className="space-y-3">
      <div className="relative">
        <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-gray-400" />
        <Input value={query} onChange={e => setQuery(e.target.value)} placeholder={t('city.search')} className="pl-9" aria-label={t('city.search')} />
      </div>
      {supplier && (
        <div className="flex items-center justify-between gap-2 rounded-md bg-blue-50 px-3 py-2 text-sm text-blue-900">
          <span className="truncate">{t('city.supplierFilter', { name: supplier.name })}</span>
          <Button variant="ghost" size="sm" onClick={onClearSupplier}>
            <X className="mr-1 h-4 w-4" /> {t('city.clearFilter')}
          </Button>
        </div>
      )}
      <div className="divide-y divide-gray-100 overflow-hidden rounded-lg border border-gray-200 bg-white shadow-sm">
        {records === null ? (
          <div className="flex justify-center p-6">
            <ThinkingOrb variant="working" size={20} />
          </div>
        ) : records.length === 0 ? (
          <p className="p-4 text-sm text-gray-600">{t('city.none')}</p>
        ) : (
          records.map(record => <RecordRow key={record.id} record={record} />)
        )}
      </div>
      {more && (
        <div className="flex justify-center">
          <Button variant="outline" onClick={() => load(records?.length ?? 0).catch(() => {})}>
            {t('city.more')}
          </Button>
        </div>
      )}
    </div>
  );
}

/** A city's public money: its contracts, tenders and budget, from the official records. */
export default function SpendingPage() {
  const { t } = useI18n();
  const { current } = useInvestigation();
  const progress = useCollectProgress();
  const [tab, setTab] = useState('summary');
  const [overview, setOverview] = useState<SpendingOverview | null>(null);
  const [supplier, setSupplier] = useState<Supplier | null>(null);
  const [year, setYear] = useState<number | null>(null);
  const [version, setVersion] = useState(0);
  const [allSignals, setAllSignals] = useState(false);

  const load = useCallback(async () => {
    if (!current) return;
    setOverview(await spendingService.overview(current.id));
    setVersion(v => v + 1);
  }, [current]);

  useEffect(() => {
    load().catch(error => console.error('Failed to load the city:', error));
  }, [load]);
  // New records arrive while collecting
  useEffect(() => {
    if (progress?.collected) load().catch(() => {});
  }, [progress?.collected, load]);

  if (!current) return null;
  const years = overview ? budgetYears(overview.budget) : [];
  const shownYear = year ?? years[0];
  const lines = overview?.budget.filter(line => Number(line.data.year ?? line.startedAt?.slice(0, 4)) === shownYear) ?? [];
  const period = Number(lines[0]?.data.period ?? 0);
  const planned = lines.reduce((sum, l) => sum + (l.planned ?? 0), 0);
  const settled = lines.reduce((sum, l) => sum + (l.actual ?? 0), 0);
  const initial = lines.reduce((sum, l) => sum + Number(l.data.initial ?? 0), 0);
  const empty = overview && overview.contracts.count + overview.purchases.count + overview.budget.length === 0;
  const openSupplier = (chosen: Supplier) => {
    setSupplier(chosen);
    setTab('contracts');
  };

  return (
    <div>
      <PageHeader title={current.name} />
      <div className="mx-auto max-w-4xl space-y-6 px-4 py-6 sm:px-8">
        <Tabs value={tab} onValueChange={setTab}>
          <TabsList className="max-w-full overflow-x-auto android:max-md:-mx-4 android:max-md:-mt-6 android:max-md:w-[calc(100%+2rem)] android:max-md:max-w-none">
            <TabsTrigger value="summary">{t('city.tabs.summary')}</TabsTrigger>
            <TabsTrigger value="contracts">{t('city.tabs.contracts')}</TabsTrigger>
            <TabsTrigger value="purchases">{t('city.tabs.purchases')}</TabsTrigger>
            <TabsTrigger value="budget">{t('city.tabs.budget')}</TabsTrigger>
          </TabsList>

          <TabsContent value="summary" className="space-y-4 pt-4">
            {overview === null ? (
              <div className="flex justify-center py-12">
                <ThinkingOrb variant="working" size={28} />
              </div>
            ) : empty ? (
              <div className="flex items-center gap-3 rounded-lg border border-gray-200 bg-gray-50 p-4 text-sm text-gray-700">
                <ThinkingOrb variant="background" size={22} />
                {t('city.empty')}
              </div>
            ) : (
              <>
                <div className="grid gap-3 sm:grid-cols-3">
                  <Figure value={moneyShort(overview.contracts.actual)} label={t('city.contracts', { count: overview.contracts.count })} detail={t('city.contractsValue')} />
                  <Figure
                    value={moneyShort(overview.purchases.planned)}
                    label={t('city.purchases', { count: overview.purchases.count })}
                    detail={
                      overview.purchases.settled > 0
                        ? t('city.awarded', { count: overview.purchases.settled, actual: moneyShort(overview.purchases.actual), planned: moneyShort(overview.purchases.settledPlanned) })
                        : t('city.purchasesValue')
                    }
                  />
                  {shownYear && <Figure value={percent(settled, planned)} label={t('city.budgetValue', { year: shownYear })} detail={t('city.budget.line', { settled: moneyShort(settled), planned: moneyShort(planned) })} />}
                </div>

                <Card title={t('signals.title')} help={t('signals.help')}>
                  {overview.signals.length === 0 ? (
                    <p className="text-sm text-gray-600">{t('signals.none')}</p>
                  ) : (
                    <>
                      <SignalList signals={allSignals ? overview.signals : overview.signals.slice(0, SIGNALS)} />
                      {!allSignals && overview.signals.length > SIGNALS && (
                        <Button variant="ghost" size="sm" onClick={() => setAllSignals(true)}>
                          {t('signals.all', { count: overview.signals.length })}
                        </Button>
                      )}
                    </>
                  )}
                </Card>

                {lines.length > 0 && (
                  <Card
                    title={t('city.budget.title', { year: shownYear })}
                    help={t('city.budget.help', { period })}
                    action={
                      <Button variant="ghost" size="sm" onClick={() => setTab('budget')}>
                        {t('city.budget.all')} <ArrowRight className="ml-1 h-4 w-4" />
                      </Button>
                    }
                  >
                    <BudgetBars lines={lines.slice(0, 6)} />
                    <BudgetLegend />
                  </Card>
                )}

                {overview.suppliers.length > 0 && (
                  <Card title={t('city.suppliers.title')} help={t('city.suppliers.help')}>
                    <ul className="-mx-4 divide-y divide-gray-100">
                      {overview.suppliers.map(s => (
                        <li key={s.cnpj}>
                          <button onClick={() => openSupplier(s)} className="flex w-full items-center gap-3 px-4 py-2.5 text-left hover:bg-gray-50">
                            <span className="min-w-0 flex-1">
                              <span className="block truncate text-sm font-medium text-gray-900">{s.name}</span>
                              <span className="flex items-center gap-2 text-xs text-gray-500">
                                {t('city.suppliers.contracts', { count: s.contracts })}
                                {(s.sanctions ?? 0) > 0 && (
                                  <span className="inline-flex items-center gap-1 rounded bg-red-50 px-1.5 font-medium text-red-700">
                                    <AlertTriangle className="h-3 w-3" /> {t('city.suppliers.sanctioned')}
                                  </span>
                                )}
                              </span>
                            </span>
                            <span className="flex-shrink-0 text-sm font-semibold tabular-nums text-gray-900">{moneyShort(s.total)}</span>
                          </button>
                        </li>
                      ))}
                    </ul>
                  </Card>
                )}
              </>
            )}
          </TabsContent>

          <TabsContent value="contracts" className="pt-4">
            <RecordList investigationId={current.id} kind="contract" supplier={supplier} onClearSupplier={() => setSupplier(null)} version={version} />
          </TabsContent>

          <TabsContent value="purchases" className="pt-4">
            <RecordList investigationId={current.id} kind="purchase" version={version} />
          </TabsContent>

          <TabsContent value="budget" className="space-y-4 pt-4">
            {lines.length === 0 ? (
              <p className="rounded-lg border border-gray-200 bg-gray-50 p-4 text-sm text-gray-700">{t('city.budget.none')}</p>
            ) : (
              <Card title={t('city.budget.title', { year: shownYear })} help={t('city.budget.help', { period })}>
                {years.length > 1 && (
                  <div className="flex gap-2">
                    {years.map(y => (
                      <Button key={y} size="sm" variant={y === shownYear ? 'secondary' : 'ghost'} onClick={() => setYear(y)} aria-pressed={y === shownYear}>
                        {y}
                      </Button>
                    ))}
                  </div>
                )}
                <div className="rounded-md bg-gray-50 p-3 text-sm text-gray-700">
                  <span className="font-semibold text-gray-900">{t('city.budget.line', { settled: money(settled), planned: money(planned) })}</span> ({percent(settled, planned)}) ·{' '}
                  {t('city.budget.initial', { value: money(initial) })}
                </div>
                <BudgetBars lines={lines} />
                <BudgetLegend />
              </Card>
            )}
          </TabsContent>
        </Tabs>
        <p className="text-xs text-gray-500">{t('city.sources')}</p>
      </div>
    </div>
  );
}
