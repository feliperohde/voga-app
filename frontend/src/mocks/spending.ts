/**
 * Mock mode: a fictional city's public money (Serra Alta, SP), as spending.rs answers it. Every
 * city, body, company and number here is made up.
 */

import type { Alert, Place, Signal, Spending, SpendingDetail, SpendingOverview, Supplier } from '@/services/spendingService';

type Handler = (args: Record<string, any>) => unknown;

export const CITY_ID = 'inv-cidade';
const day = 86_400_000;
const date = (daysAgo: number) => new Date(Date.now() - daysAgo * day).toISOString().slice(0, 10);
const year = new Date().getFullYear();

const PLACES: Place[] = [
  { ibge: '3599901', name: 'Serra Alta', uf: 'SP', cnpj: '00000000000191', population: 184_320 },
  { ibge: '4199902', name: 'Serra Alta do Sul', uf: 'PR', cnpj: null, population: 9_870 },
  { ibge: '3199903', name: 'Vale Exemplo', uf: 'MG', cnpj: null, population: 52_410 },
];

const HALL = 'PREFEITURA MUNICIPAL DE SERRA ALTA';
const HEALTH = 'FUNDO MUNICIPAL DE SAÚDE DE SERRA ALTA';

const record = (r: Partial<Spending> & Pick<Spending, 'id' | 'kind' | 'reference' | 'label'>): Spending => ({
  investigationId: CITY_ID,
  parent: null,
  bodyCnpj: '00000000000191',
  body: HALL,
  supplierCnpj: null,
  supplier: null,
  modality: null,
  status: null,
  planned: null,
  actual: null,
  publishedAt: null,
  startedAt: null,
  dueAt: null,
  endsAt: null,
  url: 'https://pncp.gov.br/app',
  data: {},
  ...r,
});

const BUDGET: [string, number, number, number, number][] = [
  // função, inicial, atualizada, empenhado, liquidado
  ['Saúde', 182_000_000, 196_400_000, 151_200_000, 128_900_000],
  ['Educação', 171_500_000, 174_100_000, 139_800_000, 121_300_000],
  ['Urbanismo', 64_000_000, 82_700_000, 41_100_000, 22_600_000],
  ['Administração', 48_300_000, 51_900_000, 40_200_000, 36_700_000],
  ['Assistência Social', 23_400_000, 24_800_000, 18_900_000, 16_100_000],
  ['Saneamento', 19_800_000, 31_500_000, 9_400_000, 4_200_000],
  ['Transporte', 15_200_000, 14_600_000, 10_100_000, 8_800_000],
  ['Cultura', 6_100_000, 5_300_000, 3_000_000, 2_400_000],
];

const budget = (y: number, period: number, share: number): Spending[] =>
  BUDGET.map(([fn, initial, updated, committed, settled]) =>
    record({
      id: `sp-b-${y}-${fn}`,
      kind: 'budget',
      reference: `3599901/${y}/${fn}`,
      label: fn,
      status: `${period}º bimestre`,
      planned: updated,
      actual: Math.round(settled * share),
      startedAt: `${y}-01-01`,
      dueAt: `${y}-12-31`,
      publishedAt: `${y}-${String(period * 2).padStart(2, '0')}-28`,
      url: 'https://apidatalake.tesouro.gov.br/ords/siconfi/tt/rreo',
      data: { year: y, period, initial, updated, committed: Math.round(committed * share), settled: Math.round(settled * share) },
    }),
  );

const RECORDS: Spending[] = [
  record({
    id: 'sp-c-1',
    kind: 'contract',
    reference: '00000000000191-2-000041/' + year,
    parent: '00000000000191-1-000017/' + year,
    label: 'Reforma e ampliação da UBS Jardim das Flores, com fornecimento de materiais e mão de obra',
    supplierCnpj: '11222333000181',
    supplier: 'CONSTRUTORA EXEMPLO LTDA',
    planned: 2_480_000,
    actual: 2_976_000,
    publishedAt: date(220),
    startedAt: date(215),
    dueAt: date(35),
    endsAt: date(-125),
    data: {
      signed: date(218),
      process: '2026/0417',
      termsAt: new Date().toISOString(),
      terms: [
        { kind: 'Termo Aditivo', number: '1', signed: date(90), added: 0, days: 90, ends: date(-55), what: 'Prorrogação do prazo de execução.', value: false, term: true, adjustment: false },
        { kind: 'Termo Aditivo', number: '2', signed: date(20), added: 496_000, days: 70, ends: date(-125), what: 'Acréscimo de serviços de cobertura e prorrogação.', value: true, term: true, adjustment: false },
      ],
    },
  }),
  record({
    id: 'sp-c-2',
    kind: 'contract',
    reference: '00000000000272-2-000112/' + year,
    label: 'Aquisição de medicamentos da atenção básica para a rede municipal',
    body: HEALTH,
    bodyCnpj: '00000000000272',
    supplierCnpj: '55666777000188',
    supplier: 'DISTRIBUIDORA FICTÍCIA DE MEDICAMENTOS LTDA',
    planned: 1_150_000,
    actual: 1_150_000,
    publishedAt: date(60),
    startedAt: date(58),
    dueAt: date(-300),
    endsAt: date(-300),
    data: { signed: date(59), process: '2026/1130', terms: [], termsAt: new Date().toISOString() },
  }),
  record({
    id: 'sp-c-3',
    kind: 'contract',
    reference: '00000000000191-2-000077/' + year,
    label: 'Impressão de cartilhas e material gráfico da campanha de vacinação',
    supplierCnpj: '99888777000166',
    supplier: 'GRÁFICA AURORA LTDA',
    planned: 186_400,
    actual: 186_400,
    publishedAt: date(12),
    startedAt: date(10),
    dueAt: date(-80),
    endsAt: date(-80),
    data: { signed: date(11), process: '2026/1502' },
  }),
  record({
    id: 'sp-c-4',
    kind: 'contract',
    reference: '00000000000191-2-000090/' + year,
    label: 'Locação de veículo para o transporte de pacientes',
    supplier: 'JOANA EXEMPLO',
    planned: 38_400,
    actual: 38_400,
    publishedAt: date(5),
    startedAt: date(4),
    dueAt: date(-361),
    endsAt: date(-361),
    data: { signed: date(4) },
  }),
  record({
    id: 'sp-p-1',
    kind: 'purchase',
    reference: '00000000000191-1-000017/' + year,
    label: 'Reforma e ampliação da UBS Jardim das Flores',
    modality: 'Concorrência - Presencial',
    status: 'Homologada',
    planned: 2_510_000,
    actual: 2_480_000,
    publishedAt: date(260),
    startedAt: date(259),
    dueAt: date(240),
  }),
  record({
    id: 'sp-p-2',
    kind: 'purchase',
    reference: '00000000000191-1-000052/' + year,
    label: 'Pavimentação asfáltica das ruas do bairro Vila Nova',
    modality: 'Pregão - Eletrônico',
    status: 'Divulgada no PNCP',
    planned: 4_320_000,
    publishedAt: date(3),
    startedAt: date(2),
    dueAt: date(-12),
  }),
  record({
    id: 'sp-p-3',
    kind: 'purchase',
    reference: '00000000000191-1-000049/' + year,
    label: 'Contratação emergencial de limpeza de bocas de lobo',
    modality: 'Dispensa',
    status: 'Homologada',
    planned: 96_000,
    actual: 95_800,
    publishedAt: date(9),
  }),
  ...budget(year, 4, 1),
  ...budget(year - 1, 6, 1.5),
];

const SUPPLIERS: Record<string, Record<string, unknown>> = {
  '11222333000181': {
    razao_social: 'CONSTRUTORA EXEMPLO LTDA',
    situacao: 'ATIVA',
    abertura: date(400),
    capital_social: 150_000,
    sanctions_checked: date(0),
    sanctions: [{ cadastro: 'CEIS', categoria: 'Impedimento/proibição de contratar com prazo determinado', orgao: 'PREFEITURA DE VALE EXEMPLO', inicio: date(500), fim: date(-200) }],
  },
  '55666777000188': { razao_social: 'DISTRIBUIDORA FICTÍCIA DE MEDICAMENTOS LTDA', situacao: 'ATIVA', abertura: '2009-03-12', capital_social: 2_000_000, sanctions_checked: date(0), sanctions: [] },
  '99888777000166': { razao_social: 'GRÁFICA AURORA LTDA', sanctions_checked: date(0), sanctions: [] },
};

const SIGNALS: Signal[] = [
  { code: 'sanctioned_at_signing', value: 0, threshold: 0, subject: 'CONSTRUTORA EXEMPLO LTDA', spendingIds: ['sp-c-1'], date: date(220) },
  { code: 'term_extended', value: 160, threshold: 90, subject: 'Reforma e ampliação da UBS Jardim das Flores', spendingIds: ['sp-c-1'], date: date(220) },
  { code: 'budget_behind', value: 13.3, threshold: 33, subject: `Saneamento · ${year}`, spendingIds: [`sp-b-${year}-Saneamento`], date: `${year}-08-28` },
  { code: 'budget_reshuffled', value: 59.1, threshold: 30, subject: `Saneamento · ${year}`, spendingIds: [`sp-b-${year}-Saneamento`], date: `${year}-08-28` },
];

const at = (daysAgo: number) => new Date(Date.now() - daysAgo * day).toISOString();
const ALERTS: Alert[] = [
  { id: 'alert-1', investigationId: CITY_ID, investigation: 'Serra Alta (SP)', kind: 'term', title: 'Aditivo: +R$ 496.000,00 e +70 dias', body: 'Reforma e ampliação da UBS Jardim das Flores', spendingId: 'sp-c-1', createdAt: at(0.2), seenAt: null },
  { id: 'alert-2', investigationId: CITY_ID, investigation: 'Serra Alta (SP)', kind: 'purchase', title: 'Licitação aberta: R$ 4.320.000,00 estimados', body: `Pavimentação asfáltica das ruas do bairro Vila Nova · propostas até ${date(-12).split('-').reverse().join('/')}`, spendingId: 'sp-p-2', createdAt: at(1), seenAt: null },
  { id: 'alert-3', investigationId: CITY_ID, investigation: 'Serra Alta (SP)', kind: 'contract', title: 'Novo contrato: R$ 38.400,00', body: 'Pessoa física · Locação de veículo para o transporte de pacientes', spendingId: 'sp-c-4', createdAt: at(4), seenAt: at(3) },
];

const plain = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

function suppliers(): Supplier[] {
  const by = new Map<string, Supplier>();
  for (const r of RECORDS.filter(r => r.kind === 'contract' && r.supplierCnpj)) {
    const s = by.get(r.supplierCnpj!) ?? { cnpj: r.supplierCnpj!, name: r.supplier ?? '', total: 0, contracts: 0, sanctions: null };
    s.total += r.actual ?? r.planned ?? 0;
    s.contracts += 1;
    const sanctions = SUPPLIERS[s.cnpj]?.sanctions as unknown[] | undefined;
    s.sanctions = sanctions ? sanctions.length : null;
    by.set(s.cnpj, s);
  }
  return [...by.values()].sort((a, b) => b.total - a.total);
}

const totals = (kind: Spending['kind']) => {
  const rows = RECORDS.filter(r => r.kind === kind);
  const settled = rows.filter(r => r.actual != null);
  return {
    count: rows.length,
    planned: rows.reduce((sum, r) => sum + (r.planned ?? 0), 0),
    actual: rows.reduce((sum, r) => sum + (r.actual ?? 0), 0),
    settled: settled.length,
    settledPlanned: settled.reduce((sum, r) => sum + (r.planned ?? 0), 0),
  };
};

/** `follow`: adds the city's investigation to the demo state and returns its id. */
export function spendingHandlers({ follow }: { follow: (place: Place) => string }): Record<string, Handler> {
  return {
    find_spending: ({ query }) => {
      const words = plain(String(query)).split(/\s+/).filter(Boolean);
      return PLACES.filter(p => words.every(w => plain(p.name).split(/\s+/).some(n => n.startsWith(w))));
    },
    follow_spending: ({ place }) => follow(place as Place),
    spending_overview: ({ investigationId }): SpendingOverview =>
      investigationId === CITY_ID
        ? {
            contracts: totals('contract'),
            purchases: totals('purchase'),
            budget: RECORDS.filter(r => r.kind === 'budget').sort((a, b) => (b.startedAt ?? '').localeCompare(a.startedAt ?? '') || (b.planned ?? 0) - (a.planned ?? 0)),
            suppliers: suppliers(),
            signals: SIGNALS,
          }
        : { contracts: totals('budget'), purchases: totals('budget'), budget: [], suppliers: [], signals: [] },
    list_spending: ({ investigationId, kind, query, supplier, offset, limit }): Spending[] => {
      if (investigationId !== CITY_ID) return [];
      const q = query ? plain(String(query)) : '';
      return RECORDS.filter(r => r.kind === kind)
        .filter(r => !q || [r.label, r.supplier, r.body, r.supplierCnpj].some(f => f && plain(f).includes(q)))
        .filter(r => !supplier || r.supplierCnpj === supplier)
        .sort((a, b) => (b.publishedAt ?? '').localeCompare(a.publishedAt ?? ''))
        .slice(offset ?? 0, (offset ?? 0) + (limit ?? 50));
    },
    get_spending: ({ id }): SpendingDetail => {
      const r = RECORDS.find(r => r.id === id);
      if (!r) throw new Error('Not found');
      return {
        record: r,
        purchase: RECORDS.find(p => p.kind === 'purchase' && p.reference === r.parent) ?? null,
        contracts: r.kind === 'purchase' ? RECORDS.filter(c => c.parent === r.reference) : [],
        supplier: (r.supplierCnpj && SUPPLIERS[r.supplierCnpj]) || null,
        signals: SIGNALS.filter(s => s.spendingIds.includes(r.id)),
      };
    },
    list_alerts: ({ investigationId }) => ALERTS.filter(a => !investigationId || a.investigationId === investigationId),
    mark_alerts_seen: ({ ids }) => {
      for (const alert of ALERTS) if (!alert.seenAt && (!ids?.length || ids.includes(alert.id))) alert.seenAt = new Date().toISOString();
    },
  };
}
