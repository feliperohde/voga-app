'use client';

import { useEffect, useState } from 'react';
import { Check, Search } from 'lucide-react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ThinkingOrb } from '@/components/ThinkingOrb';
import { useI18n } from '@/i18n';
import { android } from '@/lib/android';
import { type Place, spendingService } from '@/services/spendingService';

const SEARCH_DELAY_MS = 300;

/** Finds a city in the Tesouro's list and follows its public money; `onFollowed` gets the
 * investigation's id (a new one, or the one already following that city). */
export function FollowCity({ onFollowed }: { onFollowed: (investigationId: string) => void }) {
  const { t } = useI18n();
  const [query, setQuery] = useState('');
  const [places, setPlaces] = useState<Place[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [chosen, setChosen] = useState<Place | null>(null);
  const [following, setFollowing] = useState(false);

  useEffect(() => {
    const wanted = query.trim();
    if (wanted.length < 2) {
      setPlaces(null);
      return;
    }
    let current = true;
    const timer = setTimeout(() => {
      setSearching(true);
      spendingService
        .findCities(wanted)
        .then(found => current && setPlaces(found))
        .catch(error => current && toast.error(t('wizard.city.searchFailed'), { description: String(error) }))
        .finally(() => current && setSearching(false));
    }, SEARCH_DELAY_MS);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [query, t]);

  const follow = async () => {
    if (!chosen) return;
    setFollowing(true);
    try {
      onFollowed(await spendingService.follow(chosen));
      // Android asks for notifications now, when they mean something: this city's alerts
      android()?.askNotifications();
    } catch (error) {
      toast.error(t('wizard.city.failed'), { description: String(error) });
    } finally {
      setFollowing(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="relative">
        <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-gray-400" />
        <Input value={query} onChange={e => setQuery(e.target.value)} placeholder={t('wizard.city.search')} className="pl-9" autoFocus aria-label={t('wizard.city.search')} />
        {searching && <ThinkingOrb variant="working" size={16} className="absolute right-3 top-1/2 -translate-y-1/2" />}
      </div>
      {places && places.length === 0 && !searching && <p className="text-sm text-gray-600">{t('wizard.city.none')}</p>}
      {places && places.length > 0 && (
        <ul className="divide-y divide-gray-100 rounded-lg border border-gray-200 bg-white" role="listbox" aria-label={t('wizard.city.search')}>
          {places.map(place => {
            const selected = chosen?.ibge === place.ibge;
            return (
              <li key={place.ibge}>
                <button
                  type="button"
                  role="option"
                  aria-selected={selected}
                  onClick={() => setChosen(place)}
                  className={`flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-gray-50 ${selected ? 'bg-blue-50' : ''}`}
                >
                  <span className="min-w-0 flex-1">
                    <span className="block font-medium text-gray-900">
                      {place.name} <span className="text-gray-500">· {place.uf}</span>
                    </span>
                    {place.population != null && <span className="text-xs text-gray-500">{t('wizard.city.population', { count: place.population.toLocaleString('pt-BR') })}</span>}
                  </span>
                  {selected && <Check className="h-4 w-4 flex-shrink-0 text-blue-700" />}
                </button>
              </li>
            );
          })}
        </ul>
      )}
      <p className="text-xs text-gray-500">{t('wizard.city.first')}</p>
      <div className="flex justify-end">
        <Button onClick={follow} disabled={!chosen || following}>
          {following && <ThinkingOrb variant="working" size={16} className="mr-2" />}
          {chosen ? t('wizard.city.follow', { name: chosen.name }) : t('wizard.kind.nextSpending')}
        </Button>
      </div>
    </div>
  );
}
