import { AudioLines, Banknote, Bell, FileText, GitCompareArrows, Hash, Landmark, LayoutDashboard, MessageSquareText, Network, Newspaper, Radio, Scale, Star, Swords, type LucideIcon } from 'lucide-react';
import type { OpenContext } from '@/contexts/InvestigationContext';
import type { MessageKey } from '@/i18n';
import type { Investigation, InvestigationKind } from '@/services/investigationService';
import { IS_ANDROID } from '@/lib/utils';

export interface NavPage {
  label: MessageKey;
  href: string;
  icon: LucideIcon;
}

const POLITICS: NavPage[] = [
  { label: 'nav.overview', href: '/investigation', icon: LayoutDashboard },
  { label: 'nav.news', href: '/feed', icon: Newspaper },
  { label: 'nav.sources', href: '/sources', icon: Radio },
  { label: 'nav.documents', href: '/documents', icon: FileText },
  { label: 'nav.claims', href: '/claims', icon: Scale },
  { label: 'nav.live', href: '/live', icon: AudioLines },
  // Debates are outside every investigation, but only make sense next to politics
  { label: 'nav.debate', href: '/debate', icon: Swords },
  { label: 'nav.map', href: '/map', icon: Network },
  { label: 'nav.ask', href: '/ask', icon: MessageSquareText },
];
// No live sessions on the phone
const POLITICS_HERE = IS_ANDROID ? POLITICS.filter(page => page.href !== '/live' && page.href !== '/debate') : POLITICS;

/** A city's public money: its summary (contracts, tenders, budget) first. */
const SPENDING: NavPage[] = [
  { label: 'nav.overview', href: '/spending', icon: LayoutDashboard },
  { label: 'nav.alerts', href: '/alerts', icon: Bell },
  { label: 'nav.sources', href: '/sources', icon: Radio },
  { label: 'nav.documents', href: '/documents', icon: FileText },
  { label: 'nav.map', href: '/map', icon: Network },
  { label: 'nav.ask', href: '/ask', icon: MessageSquareText },
];

const INTEREST: NavPage[] = [
  { label: 'nav.overview', href: '/investigation', icon: LayoutDashboard },
  { label: 'nav.news', href: '/feed', icon: Newspaper },
  { label: 'nav.sources', href: '/sources', icon: Radio },
  { label: 'nav.documents', href: '/documents', icon: FileText },
  { label: 'nav.ask', href: '/ask', icon: MessageSquareText },
];

/** Several open together: what works across them (each one's other pages open it alone). */
const COMPARE: NavPage[] = [
  { label: 'nav.compare', href: '/compare', icon: GitCompareArrows },
  { label: 'nav.news', href: '/feed', icon: Newspaper },
  { label: 'nav.documents', href: '/documents', icon: FileText },
  { label: 'nav.map', href: '/map', icon: Network },
  { label: 'nav.ask', href: '/ask', icon: MessageSquareText },
];

const JOURNAL: NavPage[] = [
  { label: 'nav.journal', href: '/journal', icon: Newspaper },
  { label: 'nav.starred', href: '/journal?starred=1', icon: Star },
];

/** The pages of what is open: none on Home (no sidebar). */
export function navPages(context: OpenContext, scope: Investigation[]): NavPage[] {
  if (!context) return [];
  if (context.kind === 'journal') return JOURNAL;
  if (scope.length === 1) return scope[0].kind === 'interest' ? INTEREST : scope[0].kind === 'spending' ? SPENDING : POLITICS_HERE;
  // The Map needs someone's records
  return COMPARE.filter(page => page.href !== '/map' || scope.some(i => i.kind !== 'interest'));
}

/** Where an investigation opens: a city at its money, the others at their overview. */
export const overviewHref = (kind: InvestigationKind) => (kind === 'spending' ? '/spending' : '/investigation');

/** The icons of the kinds of investigation. */
export const KIND_ICON: Record<InvestigationKind, LucideIcon> = { politics: Landmark, interest: Hash, spending: Banknote };
