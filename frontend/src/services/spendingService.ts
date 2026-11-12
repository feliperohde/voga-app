import { invoke } from '@tauri-apps/api/core';

/** purchase: a licitação (estimated → awarded); contract: its value and end, as published → after
 * the aditivos; budget: a função's dotação atualizada → liquidado. */
export type SpendingKind = 'purchase' | 'contract' | 'budget';

/** A record of public money (spending.rs): what was planned and what happened. */
export interface Spending {
  id: string;
  investigationId: string;
  kind: SpendingKind;
  /** The PNCP number, or "ibge/year/função". */
  reference: string;
  /** A contract's purchase (its PNCP number). */
  parent: string | null;
  bodyCnpj: string | null;
  body: string | null;
  /** Null for a person (whose CPF is never kept). */
  supplierCnpj: string | null;
  supplier: string | null;
  label: string;
  modality: string | null;
  status: string | null;
  planned: number | null;
  actual: number | null;
  publishedAt: string | null;
  startedAt: string | null;
  /** The end first published. */
  dueAt: string | null;
  /** The end now (after the aditivos). */
  endsAt: string | null;
  url: string;
  data: SpendingData;
}

/** A contract's termo (aditivo, apostilamento…). */
export interface Term {
  kind: string | null;
  number: string | null;
  signed: string | null;
  added: number;
  days: number | null;
  ends: string | null;
  what: string | null;
  /** It changes the value, the term, or adjusts prices. */
  value: boolean | null;
  term: boolean | null;
  adjustment: boolean | null;
}

export interface SpendingData {
  /** contract */
  signed?: string | null;
  initial?: number | null;
  process?: string | null;
  amendment?: string | null;
  terms?: Term[];
  termsAt?: string;
  /** budget */
  year?: number;
  period?: number;
  initialBudget?: number;
  updated?: number;
  committed?: number;
  settled?: number;
  [key: string]: unknown;
}

export interface Totals {
  count: number;
  planned: number;
  actual: number;
  /** With an actual (purchases awarded), and what they had planned. */
  settled: number;
  settledPlanned: number;
}

export interface Supplier {
  cnpj: string;
  name: string;
  total: number;
  contracts: number;
  /** Entries in the sanction lists; null: not checked yet. */
  sanctions: number | null;
}

export type SignalCode =
  | 'low_discount'
  | 'over_estimate'
  | 'value_increase'
  | 'term_extended'
  | 'young_company'
  | 'sanctioned_at_signing'
  | 'top_supplier'
  | 'direct_share'
  | 'shared_partner'
  | 'budget_behind'
  | 'budget_reshuffled';

/** A formula over the records that crossed its limit (indicators.rs): something to check, never an accusation. */
export interface Signal {
  code: SignalCode;
  value: number;
  threshold: number;
  /** An object, a supplier at a body in a year, a função… */
  subject: string;
  spendingIds: string[];
  date: string | null;
}

/** Something that changed in the money followed (alerts.rs); its words are Portuguese. */
export interface Alert {
  id: string;
  investigationId: string;
  investigation: string;
  kind: 'contract' | 'purchase' | 'term' | 'ending' | 'signal';
  title: string;
  body: string;
  spendingId: string | null;
  createdAt: string;
  seenAt: string | null;
}

export interface SpendingOverview {
  contracts: Totals;
  purchases: Totals;
  /** By função, newest year first. */
  budget: Spending[];
  suppliers: Supplier[];
  /** The most recent first. */
  signals: Signal[];
}

/** A record opened, with its purchase or contracts and the supplier's public data. */
export interface SpendingDetail {
  record: Spending;
  purchase: Spending | null;
  contracts: Spending[];
  /** The company's attrs: Receita record (razao_social, situacao, abertura, capital_social, cnae…) and sanctions. */
  supplier: Record<string, unknown> | null;
  /** The signals this record is part of. */
  signals: Signal[];
}

/** A city in the Tesouro's list of entes. */
export interface Place {
  ibge: string;
  name: string;
  uf: string;
  cnpj: string | null;
  population: number | null;
}

export const spendingService = {
  findCities: (query: string) => invoke<Place[]>('find_spending', { query }),
  /** Returns the investigation's id. */
  follow: (place: Place) => invoke<string>('follow_spending', { place }),
  overview: (investigationId: string) => invoke<SpendingOverview>('spending_overview', { investigationId }),
  list: (investigationId: string, kind: SpendingKind, options: { query?: string; supplier?: string; offset?: number; limit?: number } = {}) =>
    invoke<Spending[]>('list_spending', { investigationId, kind, query: options.query ?? null, supplier: options.supplier ?? null, offset: options.offset ?? 0, limit: options.limit ?? 50 }),
  get: (id: string) => invoke<SpendingDetail>('get_spending', { id }),
  alerts: (investigationId?: string) => invoke<Alert[]>('list_alerts', { investigationId: investigationId ?? null }),
  /** No ids: all of them. */
  markAlertsSeen: (ids: string[] = []) => invoke<void>('mark_alerts_seen', { ids }),
};

/** A signal's value as the page words it: 12.5 → "12,5". */
export const signalNumber = (value: number) => (Math.round(value * 10) / 10).toLocaleString('pt-BR');

const BRL = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL', maximumFractionDigits: 0 });
const BRL_SHORT = new Intl.NumberFormat('pt-BR', { notation: 'compact', maximumFractionDigits: 1 });

/** R$ 1.234.567 */
export const money = (value: number | null | undefined) => (value == null ? '–' : BRL.format(value));
/** R$ 1,2 mi */
export const moneyShort = (value: number | null | undefined) => (value == null ? '–' : `R$ ${BRL_SHORT.format(value)}`);
/** 0.42 → 42% */
/** A share as a percent, Brazilian style: whole above 10%, one decimal below (a 0,2% discount is not 0%). */
export const percent = (part: number | null | undefined, whole: number | null | undefined) => {
  if (part == null || !whole) return '–';
  const value = (part / whole) * 100;
  const digits = value !== 0 && Math.abs(value) < 10 ? 1 : 0;
  return `${value.toLocaleString('pt-BR', { minimumFractionDigits: 0, maximumFractionDigits: digits })}%`;
};
/** Days from one ISO date to another. */
export const daysBetween = (from: string, to: string) => Math.round((Date.parse(to.slice(0, 10)) - Date.parse(from.slice(0, 10))) / 86_400_000);
