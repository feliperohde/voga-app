'use client';

import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { CheckCircle2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { ThinkingOrb } from '@/components/ThinkingOrb';
import { VogaMark } from '@/components/VogaMark';
import { useUpdates } from '@/components/UpdateProvider';
import { UiLanguageSelect } from '@/i18n/UiLanguageSelect';
import { useI18n } from '@/i18n';
import { IS_ANDROID } from '@/lib/utils';
import { openExternal } from '@/lib/openExternal';

/** Where the public data comes from (Play Store policy: every government source, with a working link). */
const SOURCES: [string, string][] = [
  ['Portal Nacional de Contratações Públicas (PNCP)', 'https://pncp.gov.br'],
  ['Tesouro Nacional (SICONFI)', 'https://siconfi.tesouro.gov.br'],
  ['IBGE', 'https://servicodados.ibge.gov.br'],
  ['Controladoria-Geral da União, Portal da Transparência (CEIS, CNEP, CEPIM, emendas)', 'https://portaldatransparencia.gov.br/download-de-dados'],
  ['Transferegov', 'https://www.gov.br/transferegov'],
  ['Receita Federal (CNPJ), via minhareceita.org', 'https://dados.gov.br/dados/conjuntos-dados/cadastro-nacional-da-pessoa-juridica---cnpj'],
  ['Portal da Transparência do Estado de São Paulo', 'https://www.transparencia.sp.gov.br'],
  ['Câmara dos Deputados', 'https://dadosabertos.camara.leg.br'],
  ['Senado Federal', 'https://www12.senado.leg.br/dados-abertos'],
  ['Tribunal Superior Eleitoral', 'https://dadosabertos.tse.jus.br'],
  ['Assembleia Legislativa de São Paulo', 'https://www.al.sp.gov.br'],
  ['Dados abertos de Minas Gerais', 'https://dados.mg.gov.br'],
  ['Dados abertos do Espírito Santo', 'https://dados.es.gov.br'],
  ['Dados abertos da Bahia', 'https://dados.ba.gov.br'],
  ['Querido Diário (diários oficiais dos municípios)', 'https://queridodiario.ok.org.br'],
];

export function About() {
  const { t } = useI18n();
  const [version, setVersion] = useState('');
  const { checkNow, checking } = useUpdates();

  useEffect(() => {
    getVersion().then(setVersion).catch(console.error);
  }, []);

  return (
    <div className="space-y-6">
      <div className="space-y-3 rounded-lg border border-gray-200 bg-white p-6 text-center shadow-sm">
        <div className="flex justify-center">
          <VogaMark size={56} />
        </div>
        <div>
          <h3 className="text-xl font-semibold text-gray-900">Voga</h3>
          {version && <span className="text-sm text-gray-500">v{version}</span>}
        </div>
        <p className="text-sm text-gray-600">{t('about.tagline')}</p>
        {!IS_ANDROID && (
          <Button variant="outline" size="sm" onClick={checkNow} disabled={checking}>
            {checking ? <ThinkingOrb variant="working" size={14} className="mr-2" /> : <CheckCircle2 className="mr-2 h-3 w-3" />}
            {checking ? t('about.checking') : t('about.checkUpdates')}
          </Button>
        )}
        <p className="text-xs text-gray-500">{t('about.privacy')}</p>
      </div>
      <div className="space-y-3 rounded-lg border border-gray-200 bg-white p-6 shadow-sm">
        <h3 className="font-semibold text-gray-900">{t('about.sources.title')}</h3>
        <p className="text-sm text-gray-600">{t('about.sources.notGovernment')}</p>
        <ul className="space-y-1 text-sm">
          {SOURCES.map(([name, url]) => (
            <li key={url}>
              <button type="button" className="text-left text-gray-900 underline-offset-2 hover:underline" onClick={() => openExternal(url)}>
                {name}
              </button>
              <span className="block break-all text-xs text-gray-500">{url}</span>
            </li>
          ))}
        </ul>
      </div>
      <div className="rounded-lg border border-gray-200 bg-white p-6 shadow-sm">
        <UiLanguageSelect />
      </div>
    </div>
  );
}
