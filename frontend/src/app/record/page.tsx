'use client';

import { Suspense, useEffect, useState } from 'react';
import { useRouter, useSearchParams } from 'next/navigation';
import { AlertTriangle, CheckCircle2, ExternalLink } from 'lucide-react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { PageHeader } from '@/components/PageHeader';
import { ThinkingOrb } from '@/components/ThinkingOrb';
import { RecordRow, SignalList } from '@/components/SpendingParts';
import { formatDate, useI18n } from '@/i18n';
import { openExternal } from '@/lib/openExternal';
import { daysBetween, money, percent, type SpendingDetail, spendingService } from '@/services/spendingService';

interface Sanction {
  cadastro?: string;
  categoria?: string;
  orgao?: string;
  inicio?: string;
  fim?: string;
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex justify-between gap-4 py-2 text-sm">
      <dt className="text-gray-500">{label}</dt>
      <dd className="min-w-0 text-right text-gray-900">{children}</dd>
    </div>
  );
}

function Section({ title, help, children }: { title: string; help?: string; children: React.ReactNode }) {
  return (
    <section className="space-y-2 rounded-lg border border-gray-200 bg-white p-4 shadow-sm">
      <div>
        <h2 className="font-semibold text-gray-900">{title}</h2>
        {help && <p className="text-sm text-gray-600">{help}</p>}
      </div>
      {children}
    </section>
  );
}

const cnpjText = (cnpj: string) => cnpj.replace(/^(\d{2})(\d{3})(\d{3})(\d{4})(\d{2})$/, '$1.$2.$3/$4-$5');

/** One purchase or contract: planned vs actual in value and time, its termos, its tender and its supplier. */
function RecordView() {
  const { t, locale } = useI18n();
  const router = useRouter();
  const id = useSearchParams()?.get('id') ?? '';
  // A record is a detail: its way back is the arrow at the top (the city, or the alert it came from)
  const back = () => (window.history.length > 1 ? router.back() : router.push('/spending'));
  const [detail, setDetail] = useState<SpendingDetail | null>(null);

  useEffect(() => {
    if (!id) return;
    spendingService
      .get(id)
      .then(setDetail)
      .catch(error => toast.error(t('record.loadFailed'), { description: String(error) }));
  }, [id, t]);

  if (!detail) {
    return (
      <div>
        <PageHeader onBack={back} />
        <div className="flex justify-center py-16">
          <ThinkingOrb variant="working" size={28} />
        </div>
      </div>
    );
  }
  const { record, purchase, contracts, supplier, signals } = detail;
  const kind = record.kind;
  const day = (iso: string | null | undefined) => (iso ? formatDate(locale, iso.slice(0, 10)) : '–');
  const extended = record.dueAt && record.endsAt && record.endsAt > record.dueAt ? daysBetween(record.dueAt, record.endsAt) : 0;
  const difference = record.planned != null && record.actual != null ? record.actual - record.planned : null;
  const terms = record.data.terms ?? [];
  const sanctions = (supplier?.sanctions as Sanction[] | undefined) ?? null;

  return (
    <div>
      <PageHeader title={t(`record.kind.${kind}`)} onBack={back} />
      <div className="mx-auto max-w-3xl space-y-4 px-4 py-6 sm:px-8">
        <div className="space-y-1">
          <h1 className="text-lg font-semibold text-gray-900">{record.label}</h1>
          <p className="text-sm text-gray-600">{record.body}</p>
        </div>

        {signals.length > 0 && (
          <section className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-2">
            <h2 className="pt-1 text-sm font-semibold text-amber-900">{t('signals.title')}</h2>
            <SignalList signals={signals} current={record.id} />
          </section>
        )}

        <div className="grid grid-cols-2 gap-3">
          <div className="rounded-lg border border-gray-200 bg-white p-4 shadow-sm">
            <div className="text-sm text-gray-500">{t(`record.planned.${kind}`)}</div>
            <div className="text-xl font-semibold tabular-nums text-gray-900">{money(record.planned)}</div>
          </div>
          <div className="rounded-lg border border-gray-200 bg-white p-4 shadow-sm">
            <div className="text-sm text-gray-500">{t(`record.actual.${kind}`)}</div>
            <div className="text-xl font-semibold tabular-nums text-gray-900">{record.actual == null ? t('record.notYet') : money(record.actual)}</div>
            {difference != null && difference !== 0 && (
              <div className="text-xs font-medium text-amber-700">
                {kind === 'contract'
                  ? t('record.change', { percent: percent(difference, record.planned) })
                  : t(difference < 0 ? 'record.discount' : 'record.over', { percent: percent(Math.abs(difference), record.planned) })}
              </div>
            )}
          </div>
        </div>

        <Section title={t('record.dates')}>
          <dl className="divide-y divide-gray-100">
            {kind === 'contract' && (
              <>
                {record.supplier && (
                  <Row label={t('record.supplier')}>
                    {record.supplier}
                    {record.supplierCnpj ? <span className="block text-xs text-gray-500">{cnpjText(record.supplierCnpj)}</span> : <span className="block text-xs text-gray-500">{t('city.personSupplier')}</span>}
                  </Row>
                )}
                <Row label={t('record.signed')}>{day(record.data.signed)}</Row>
                <Row label={t('record.starts')}>{day(record.startedAt)}</Row>
                <Row label={t('record.due')}>{day(record.dueAt)}</Row>
                <Row label={t('record.ends')}>
                  {day(record.endsAt)}
                  {extended > 0 && <span className="block text-xs font-medium text-amber-700">{t('record.extended', { count: extended })}</span>}
                </Row>
              </>
            )}
            {kind === 'purchase' && (
              <>
                {record.modality && <Row label={t('record.modality')}>{record.modality}</Row>}
                {record.status && <Row label={t('record.status')}>{record.status}</Row>}
                <Row label={t('record.published')}>{day(record.publishedAt)}</Row>
                {(record.startedAt || record.dueAt) && <Row label={t('record.proposals')}>{t('record.proposalsWindow', { from: day(record.startedAt), to: day(record.dueAt) })}</Row>}
              </>
            )}
            {typeof record.data.process === 'string' && record.data.process && <Row label={t('record.process')}>{record.data.process}</Row>}
          </dl>
        </Section>

        {kind === 'contract' && (
          <Section title={t('record.terms.title')} help={t('record.terms.help')}>
            {terms.length === 0 ? (
              <p className="text-sm text-gray-600">{t('record.terms.none')}</p>
            ) : (
              <ol className="space-y-3 border-l-2 border-gray-200 pl-4">
                {terms.map((term, i) => (
                  <li key={i} className="space-y-0.5 text-sm">
                    <p className="font-medium text-gray-900">
                      {term.kind ?? '–'} {term.number && <span className="text-gray-500">nº {term.number}</span>} · {day(term.signed)}
                    </p>
                    <p className="text-gray-700">
                      {[
                        term.added > 0 && t('record.terms.added', { value: money(term.added) }),
                        term.added < 0 && t('record.terms.removed', { value: money(-term.added) }),
                        (term.days ?? 0) > 0 && t('record.terms.days', { count: term.days ?? 0 }),
                        term.ends && t('record.terms.until', { date: day(term.ends) }),
                        term.adjustment && t('record.terms.adjustment'),
                      ]
                        .filter(Boolean)
                        .join(' · ')}
                    </p>
                    {term.what && <p className="text-xs text-gray-500">{term.what}</p>}
                  </li>
                ))}
              </ol>
            )}
          </Section>
        )}

        {purchase && (
          <Section title={t('record.purchase')}>
            <div className="-mx-4 -mb-2">
              <RecordRow record={purchase} />
            </div>
          </Section>
        )}
        {contracts.length > 0 && (
          <Section title={t('record.contracts')}>
            <div className="-mx-4 -mb-2 divide-y divide-gray-100">
              {contracts.map(c => (
                <RecordRow key={c.id} record={c} />
              ))}
            </div>
          </Section>
        )}

        {record.supplierCnpj && (
          <Section title={t('record.company.title')}>
            <dl className="divide-y divide-gray-100">
              {typeof supplier?.razao_social === 'string' && <Row label={t('record.supplier')}>{supplier.razao_social}</Row>}
              {typeof supplier?.abertura === 'string' && <Row label="">{t('record.company.opened', { date: day(supplier.abertura) })}</Row>}
              {supplier?.capital_social != null && <Row label="">{t('record.company.capital', { value: money(Number(supplier.capital_social)) })}</Row>}
              {typeof supplier?.situacao === 'string' && <Row label="">{t('record.company.situation', { value: supplier.situacao })}</Row>}
            </dl>
            {sanctions === null || supplier?.sanctions_checked == null ? (
              <p className="text-sm text-gray-600">{t('record.company.unchecked')}</p>
            ) : sanctions.length === 0 ? (
              <p className="flex items-center gap-2 text-sm text-green-800">
                <CheckCircle2 className="h-4 w-4" /> {t('record.company.clean')}
              </p>
            ) : (
              <div className="space-y-2 rounded-md bg-red-50 p-3 text-sm text-red-900">
                <p className="flex items-center gap-2 font-medium">
                  <AlertTriangle className="h-4 w-4" /> {t('record.company.sanctions')}
                </p>
                <ul className="list-disc space-y-1 pl-5">
                  {sanctions.map((s, i) => (
                    <li key={i}>
                      {t('record.company.sanction', {
                        list: s.cadastro ?? '',
                        category: s.categoria ?? '',
                        body: s.orgao ?? '',
                        from: day(s.inicio),
                        to: s.fim ? t('record.company.sanctionTo', { date: day(s.fim) }) : '',
                      })}
                    </li>
                  ))}
                </ul>
                <p className="text-xs">{t('record.company.sanctionsHelp')}</p>
              </div>
            )}
          </Section>
        )}

        <p className="text-xs text-gray-500">{t('record.notice')}</p>
        <Button variant="outline" onClick={() => openExternal(record.url)}>
          <ExternalLink className="mr-2 h-4 w-4" /> {t(kind === 'budget' ? 'record.openSource' : 'record.open')}
        </Button>
      </div>
    </div>
  );
}

export default function RecordPage() {
  return (
    <Suspense fallback={null}>
      <RecordView />
    </Suspense>
  );
}
