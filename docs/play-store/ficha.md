# Voga na Google Play: textos e respostas do Play Console

Tudo o que se cola no Play Console, num lugar só. Ao mudar o app, revise a seção correspondente.

## Ficha principal da loja (Crescer › Presença na loja › Ficha principal)

**Nome do app** (até 30 caracteres)

    Voga: dinheiro público

**Descrição curta** (até 80 caracteres)

    Licitações, contratos e orçamento da sua cidade, direto dos registros oficiais.

**Descrição completa** (até 4.000 caracteres)

    O Voga ajuda você a acompanhar, na palma da mão, o que acontece com o dinheiro público da sua cidade.

    Escolha uma cidade e o Voga reúne, direto dos registros oficiais:
    • as licitações da prefeitura, com o valor estimado e o valor homologado;
    • os contratos, com o valor e o prazo de quando foram assinados e de agora, incluindo os aditivos;
    • o orçamento por área (saúde, educação, urbanismo…): quanto estava previsto e quanto já foi gasto;
    • as empresas contratadas, com o cadastro na Receita e as listas de sanções.

    SINAIS PARA CONFERIR
    O Voga faz as contas e mostra o que vale olhar de perto: contrato que cresceu mais de 25% com aditivos, prazo esticado, licitação homologada quase sem desconto, empresa aberta pouco antes de assinar ou em lista de sanções, um fornecedor com a maior parte dos contratos de um órgão, área do orçamento gastando muito abaixo do ritmo do ano. Cada sinal mostra a conta e os registros que levaram a ele. Sinais não são acusações: diferenças têm muitas razões legais, e o Voga mostra os registros para você conferir.

    ALERTAS
    Receba notificações quando aparecer um contrato novo, uma licitação aberta, um aditivo ou um contrato perto de terminar nas cidades que você acompanha, mesmo com o app fechado.

    SEM CADASTRO, SEM SERVIDOR
    O Voga não pede conta, não coleta dados seus e não tem publicidade. Tudo fica guardado no seu celular. A inteligência artificial é opcional: se quiser fazer perguntas sobre o que foi coletado, conecte um serviço que você já usa.

    SOFTWARE LIVRE
    O código é aberto (GPL-3.0) em github.com/feliperohde/voga-app, para qualquer pessoa conferir como ele funciona.

    O VOGA NÃO É UM APLICATIVO DO GOVERNO
    O Voga não tem ligação com nenhum órgão público. Ele lê dados que os próprios órgãos publicam:
    • Portal Nacional de Contratações Públicas (PNCP): pncp.gov.br
    • Tesouro Nacional (SICONFI): siconfi.tesouro.gov.br
    • Controladoria-Geral da União (CEIS, CNEP, CEPIM): portaldatransparencia.gov.br
    • Câmara dos Deputados, Senado Federal, Tribunal Superior Eleitoral e Portal da Transparência
    • Cadastro público de empresas (Receita Federal) via minhareceita.org

**Categoria:** Ferramentas
(Evite "Notícias e revistas": essa categoria cai na política de apps de notícias, que pede dados de editora.)

**Tags:** governo, transparência, finanças.

**E-mail de contato:** contact@paideica.com
**Site:** https://feliperohde.github.io/voga/
**Política de privacidade:** https://feliperohde.github.io/voga/privacidade.html

**Recursos gráficos** (gerados em `docs/play-store/`):
- ícone 512 × 512 PNG;
- recurso gráfico 1024 × 500 PNG;
- de 4 a 8 capturas de celular 1080 × 1920, com a cidade fictícia do modo demonstração.

## Conteúdo do app (Política › Conteúdo do app)

- **Política de privacidade:** https://feliperohde.github.io/voga/privacidade.html
- **Anúncios:** não, o app não contém anúncios.
- **ID de publicidade:** não. Nenhum SDK de anúncios ou de análise; o manifesto do AAB não tem `com.google.android.gms.permission.AD_ID` (confira antes de mudar a resposta se entrar uma biblioteca nova).
- **Acesso ao app:** todas as funcionalidades estão disponíveis sem acesso especial (sem login).
- **Classificação do conteúdo** (questionário IARC), categoria **Utilitário, produtividade, comunicação ou outro**:
  - violência, sexo, linguagem imprópria, drogas: não;
  - interação entre usuários / conteúdo gerado por usuários: não;
  - compartilha a localização do usuário: não;
  - compras digitais: não.
- **Público-alvo:** 18 anos ou mais. Não é direcionado a crianças.
- **App de notícias:** não.
- **Apps governamentais:** o app **não** é de um órgão público e não é desenvolvido em nome de um.
- **Recursos financeiros:** nenhum (não é um app de serviços financeiros).
- **Saúde:** não.

### Segurança dos dados

- O app coleta ou compartilha algum dos tipos de dados do usuário? **Não**.
  - Nada é enviado a um servidor do desenvolvedor: não existe servidor.
  - As consultas a fontes públicas não carregam dados do usuário.
  - A IA é opcional e configurada pelo próprio usuário com a chave dele; conta como transferência iniciada pelo usuário para um serviço que ele escolheu. Vale reler a orientação vigente da Play sobre "dados processados apenas no dispositivo" e "transferências iniciadas pelo usuário" antes de enviar.
- Os dados são criptografados em trânsito? **Sim** (HTTPS).
- O usuário pode pedir a exclusão dos dados? Os dados ficam só no aparelho: o usuário apaga no app ou desinstalando.

### Permissões declaradas

- `INTERNET`, `ACCESS_NETWORK_STATE`: consultar as fontes públicas.
- `POST_NOTIFICATIONS`: alertas das cidades acompanhadas.
- `WAKE_LOCK`, `RECEIVE_BOOT_COMPLETED`: vêm do WorkManager, que agenda a coleta em segundo plano.
- O app não usa serviço em primeiro plano, então não há declaração de tipo de serviço.

## Teste fechado (Testar e lançar › Teste fechado)

1. Crie a faixa "Teste fechado – Alpha", com o país Brasil.
2. Crie uma lista de e-mails de testadores (≥ 12 contas Google) e envie a eles o link de participação.
3. Suba o AAB (`frontend/src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab`).
4. Notas da versão: o "O que há de novo" (abaixo).
5. Os 12 testadores precisam ficar inscritos por 14 dias seguidos. Depois disso, use Painel › Solicitar acesso à produção.

### O que há de novo (até 500 caracteres)

    Primeira versão do Voga no Android. Escolha uma cidade e acompanhe as licitações e os contratos da prefeitura (PNCP), com aditivos e prazos, e o orçamento por área (SICONFI): previsto e gasto. Sinais para conferir apontam o que vale olhar de perto, e os alertas avisam de contratos novos, licitações abertas e aditivos, mesmo com o app fechado. Sem cadastro: tudo fica no seu celular.
