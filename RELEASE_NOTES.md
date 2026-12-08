# Notas de versão

As versões mais recentes ficam no topo. Cada entrada descreve, para quem usa o Voga, o que mudou naquela versão.

## [0.5.2] - 2026-11-16

### Mudanças
- **De onde vêm os dados.** Em **Configurações › Sobre**, uma lista mostra todas as fontes públicas que o Voga consulta, cada uma com o endereço oficial (toque para abrir), e deixa claro que o Voga não é um aplicativo do governo nem tem ligação com órgãos públicos. A página de uma cidade lembra, no pé, que os dados vêm do PNCP e do SICONFI.

## [0.5.1] - 2026-11-11

### Mudanças
- **Tela inteira no celular.** A barra do topo vai até o relógio, as páginas terminam acima da barra de navegação e os ícones das barras do Android acompanham o tema claro ou escuro escolhido no Voga.
- **Com cara de app Android.** No celular, a barra do topo mostra o título da página e, à esquerda, a seta para voltar, como em qualquer app Android: da cidade para o Início, de Fontes, Documentos, Mapa ou Perguntar para a cidade, de uma licitação ou um contrato para a tela anterior. As outras páginas da cidade ficam no menu ⋮, à direita; o menu lateral fica só no computador. As abas, botões, campos, menus e avisos seguem o visual do Android, e o app usa a fonte do celular. O botão voltar do Android fecha o que estiver aberto (o teclado, um menu, uma janela) ou volta um passo do guia do primeiro acesso antes de voltar de página.
- **Em português.** No Android, o Voga abre em português mesmo num celular configurado em outro idioma. Dá para trocar em **Configurações › Sobre**.
- **Feito para o dedo.** Em telas de toque, botões, abas, campos e menus têm pelo menos o tamanho de uma ponta de dedo. No computador, continuam compactos.
- **Notificações na hora certa.** O Voga pede permissão para notificar quando você acompanha a primeira cidade, e não mais ao abrir pela primeira vez. Se as notificações estiverem desligadas, a página de Alertas mostra um botão para ativá-las.
- **As cores do Voga.** Botões, links, seleção e as barras do orçamento passam a usar o verde-petróleo do ícone do Voga no lugar do azul, nos temas claro e escuro.
- **Achados mais fáceis de ler no celular.** Num achado da IA (possível contradição ou promessa cumprida), o texto ocupa a largura toda e os botões Confirmar e Rejeitar ficam numa linha embaixo. Em Promessas, Todas, A revisar, Contraditas e Cumpridas viraram abas, e os dois filtros dividem a mesma linha.

### Correções
- Diferenças pequenas apareciam como 0%: um desconto de 0,2% saía "0% abaixo do estimado". Abaixo de 10%, a porcentagem agora tem uma casa decimal.
- Os seletores cortavam o texto no meio de uma palavra; agora ele termina em reticências.
- Em **Fontes**, uma cidade mostrava o cartão **Tipo** com o seletor vazio. Uma cidade não muda de tipo, e o cartão não aparece mais para ela.
- No celular, o campo de **Perguntar** e a parte de baixo do **Mapa** ficavam escondidos sob a barra do topo, e as instruções do Mapa falavam em mouse.

## [0.5.0] - 2026-11-09

### Novidades
- **Acompanhar uma cidade.** Em **Início › Acompanhar uma cidade**, ou no guia em **Uma cidade**, você busca a cidade pelo nome. O Voga passa a coletar, dos registros oficiais, as licitações e os contratos da prefeitura publicados no PNCP desde janeiro de 2025 e o orçamento por área (saúde, educação, urbanismo…) do SICONFI, do Tesouro Nacional. Não precisa de IA.
- **Previsto e realizado, lado a lado.** A página da cidade mostra:
  - quanto do orçamento do ano cada área já gastou (liquidado), do quanto estava previsto;
  - as licitações, com o valor estimado e o homologado;
  - os contratos, com o valor e o prazo de quando foram assinados e de agora;
  - os maiores fornecedores, com um aviso quando algum está numa lista de sanções.
  
  Toque num fornecedor para ver os contratos dele, ou busque por objeto, órgão ou CNPJ.
- **Os aditivos de cada contrato.** Ao abrir um contrato, o Voga busca no PNCP os termos aditivos e mostra o que cada um mudou: o valor acrescido, os dias a mais e a nova vigência. O contrato também traz a licitação de origem e os dados da empresa na Receita e nas listas de sanções, com as datas, para você conferir. Uma sanção é um fato publicado, não uma acusação.
- **Sinais para conferir.** A página da cidade e cada contrato mostram o que vale olhar de perto, com a conta e os registros que levaram a ela:
  - licitação homologada com quase nenhum desconto sobre o estimado, ou acima dele;
  - contrato que cresceu mais de 25% com os aditivos (o limite da lei) ou cujo prazo foi esticado em mais da metade;
  - empresa aberta menos de seis meses antes de assinar, ou em lista de sanções na data da assinatura;
  - um só fornecedor com mais da metade do que um órgão contratou no ano, ou muitas compras sem licitação;
  - fornecedores do mesmo órgão com um sócio em comum;
  - área do orçamento gastando bem abaixo do ritmo do ano, ou com o previsto muito mudado desde o orçamento inicial.
  
  Os sinais não são acusações: diferenças têm muitas razões legais, e o Voga mostra os registros para você conferir.
- **Alertas.** O sino no Início leva aos **Alertas**: contratos novos, licitações abertas para propostas, aditivos, contratos que terminam na semana e sinais em registros recentes das cidades que você acompanha. O Voga também confere sozinho os aditivos dos maiores contratos em vigor, uma vez por semana.
- **No celular, com o app fechado.** O Android acorda o Voga mais ou menos a cada meia hora (com internet e bateria) para coletar e avisar por notificação o que mudou. Na rede móvel, os arquivos grandes do governo esperam o Wi-Fi.
- **Voga no Android, em testes.** O Voga agora também roda em celulares Android, e no celular as cidades aparecem primeiro. As sessões ao vivo, os debates, os vídeos do YouTube, os modelos de IA integrados e o flowsint ficam só no computador. No celular, a IA é opcional: em **Configurações › IA**, você conecta um provedor que já usa, e sem ela a busca funciona por palavras-chave.

### Mudanças
- **Contratos coletados de novo.** As prefeituras que você já acompanha são coletadas outra vez desde o início do mandato, para preencher a página nova. As notícias e os documentos já guardados não se repetem.
- **Fornecedores no Mapa.** A prefeitura agora aparece ligada aos maiores fornecedores de cada ano, com o total contratado no ano. Antes, só apareciam os fornecedores que já estavam no Mapa, e dois contratos da mesma empresa assinados no mesmo dia viravam um só.
- **Coleta mais justa entre as cidades.** Uma prefeitura grande não segura mais a coleta das outras: cada rodada do PNCP tem alguns minutos, e o período coletado de cada vez se ajusta ao tamanho da cidade.
- **Sanções conferidas para todos.** Toda empresa contratada pela prefeitura passa a ser conferida nas listas de sanções, não só as que já estavam no Mapa.

### Correções
- Prefeituras que publicam no PNCP sem informar o poder (como Jales, SP) ficavam de fora: as licitações e os contratos delas agora são coletados. Só a Câmara Municipal e o Judiciário ficam de fora.
### Limitações conhecidas
- O orçamento mostra o valor liquidado (a despesa reconhecida), não o pago: o relatório do SICONFI por área não traz o pagamento.
- O valor com aditivos e o prazo atual de um contrato aparecem quando você o abre, que é quando o Voga lê os termos no PNCP.
- As obras do Obrasgov ainda não entram: a API pública está lenta e não filtra as obras por cidade de forma confiável.
- Numa cidade grande, o mandato inteiro leva algumas horas para chegar, dois meses por vez.
- A versão Android ainda não está na Play Store.
- O Android decide a hora exata da coleta em segundo plano (economia de bateria): pode atrasar, sobretudo com o celular parado.
- Os alertas e as notificações estão só em português.
- Os sinais usam limites fixos, calibrados à mão; podem apontar demais numa cidade e de menos em outra.

## [0.4.0] - 2026-10-30

### Mudanças
- **Todos os recursos liberados, sem prazo.** O Voga não tem mais período de avaliação nem chave de licença. **Perguntar**, **Mapa**, **Ao vivo** e **Debate**, os dados oficiais (Câmara, Senado, TSE e os outros registros) e a descoberta automática (buscas de notícias e vídeos, links seguidos, busca na web e sugestões da IA) funcionam sempre, em qualquer versão. Se a sua avaliação já tinha terminado, tudo volta a funcionar ao atualizar, e as fontes que tinham parado voltam a coletar na próxima rodada.
- O aviso de avaliação na barra lateral e a aba **Licença** em **Configurações** foram removidos.
- **Enviar ao flowsint** agora aparece para todos: a aba **flowsint** em **Configurações** e o botão no **Mapa**. Para usá-lo no computador, é preciso ter o Docker Desktop ou o OrbStack instalado; também dá para usar um servidor flowsint.
- **Visual mais limpo.** As páginas agora ocupam a janela inteira, sem a moldura arredondada em volta. O logo do Voga fica sempre no mesmo lugar, no alto à esquerda (no Mac, logo depois dos botões da janela), seja no Início, na barra lateral ou nas Configurações; clicar nele leva ao Início.
- **Títulos inteiros.** Títulos longos agora quebram em mais de uma linha em vez de serem cortados com "…". Numa notícia ou documento aberto, o título aparece no começo do texto, como manchete, e a barra do alto fica só com **Voltar** e os botões.
- **O Voga agora é software livre.** O código está aberto em [github.com/feliperohde/voga-app](https://github.com/feliperohde/voga-app), sob a licença GPL-3.0: qualquer pessoa pode ler, conferir e melhorar como o Voga coleta e analisa o que acompanha.
- **Atualizações em português.** O aviso de versão nova e a janela de atualização agora seguem o idioma do Voga, mostram as novidades da versão formatadas e o andamento do download. O Voga procura versões novas ao abrir e, se ficar aberto, uma vez por dia. **Procurar atualizações**, no ícone da barra de menus, agora avisa quando você já está na versão mais recente.

## [0.3.0] - 2026-10-29

### Novidades
- **Uma tela de início com tudo o que você acompanha.** O Voga agora abre num painel em cards:
  - **Minhas investigações.** Cada uma mostra o que está fazendo (coletando, com o andamento, indexando, pausada, fora do horário ou com fontes falhando), a última contradição, promessa cumprida, fala checada ou escândalo, quantas fontes e documentos tem, quanto espera sua revisão, quando foi atualizada, o agendamento e quanto espaço ocupa no computador. O que ainda não foi revisado aparece marcado **a revisar**, nunca como fato.
  - **Jornal.** As últimas notícias dos assuntos que você acompanha, em cards com imagem.
  - **Placar.** Os números grandes do que foi confirmado: contradições, falas checadas como falsas, promessas cumpridas e falas verdadeiras, e escândalos. Também mostra quem tem mais contradições e falas falsas confirmadas. Só conta o que uma pessoa confirmou; o que espera revisão aparece à parte, e cada número leva às provas.
  - Cards para começar uma nova investigação ou um novo acompanhamento, que já abrem o guia no tipo certo.
- **O Jornal ganhou imagens.** Cada notícia, vídeo ou post agora vem com a sua imagem. Em **Configurações › Coleta**, você escolhe entre guardar uma cópia no computador (baixada uma vez, com o mesmo cuidado com os sites da coleta), carregar a imagem do site a cada vez, ou os dois (o padrão). O Jornal reúne as notícias de todos os acompanhamentos, com filtro por assunto, favoritas e ordem por data ou relevância.
- **Escândalos.** Abra uma notícia e use o botão da sirene para marcá-la como escândalo e dizer quem ela envolve. A IA também sugere, ao ler as notícias, quando uma delas relata investigação, denúncia, operação ou condenação de alguém que você acompanha, com o trecho que diz isso; a sugestão só conta depois que você confirma. Na **Visão geral**, a seção **Escândalos e sanções** também mostra as empresas em listas de sanções ligadas a cada pessoa: com quem gastou, quem recebeu ou foi paga com as suas emendas, quem a prefeitura contratou. Ligação e sanção aparecem lado a lado, com as datas, e não são tratadas como acusação.
- **Comparar investigações e assuntos.** No Início, use **Comparar** e escolha duas ou mais investigações ou acompanhamentos; numa investigação aberta, use **Comparar com…** no seletor. A nova página **Comparação** mostra:
  - onde se conectam: as notícias que ficam entre os dois interesses e os documentos que os dois coletaram;
  - o que têm em comum nos registros: partidos, projetos e empresas, e como cada um se liga a eles;
  - em quantas votações votaram juntos e quando divergiram;
  - os temas das promessas de cada um, lado a lado;
  - onde divergem: o que cada lado tem de mais próprio;
  - quanto cada um coletou por semana.

  Um botão pede à IA um resumo de onde se conectam, onde divergem e o que ainda falta saber, citando os trechos. Com várias abertas, **Notícias**, **Documentos**, **Mapa** e **Perguntar** valem para todas juntas: no Mapa, o que aparece em mais de uma ganha um contorno, e o Perguntar responde com as fontes de todas.
- **Emendas estaduais.** Em **Dados oficiais**, o Voga agora também procura a pessoa nas emendas dos deputados estaduais de São Paulo, Minas Gerais, Espírito Santo e Bahia, publicadas pelo portal de transparência de cada estado. Vinculada, cada emenda vira um documento com o órgão que a executa, o objeto, a cidade ou região, os valores empenhados, liquidados e pagos e quem recebeu. Em Minas Gerais e no Espírito Santo, quem recebeu vem com o CNPJ: no Mapa, a emenda aparece ligada à prefeitura, ao fundo ou à entidade, que ganham o cadastro da Receita, os sócios e as sanções como as outras empresas. Na Bahia, cada emenda traz os pagamentos, com a data, quem recebeu e para quê.
- **Agendamento da coleta por investigação.** Em **Fontes › Agendamento da coleta**, cada investigação tem o seu: com que frequência buscar feeds, notícias, vídeos, páginas, diários oficiais e dados oficiais (de 30 minutos a uma vez por semana, ou o padrão de cada fonte); em que horário e em que dias da semana o Voga pode ir à internet por ela, por exemplo só à noite ou só em dias úteis; e um botão para pausar toda a coleta da investigação, sem pausar fonte por fonte. Fora do horário, o que vencer espera o próximo horário. **Rodar agora** numa fonte funciona sempre, mesmo com a coleta pausada.
- **Mais sanções conferidas.** Cada empresa do Mapa agora também é conferida no CEPIM, a lista federal de entidades sem fins lucrativos impedidas de receber recursos (o que importa para as associações e ONGs que recebem emendas), e nas sanções do Estado de São Paulo (empresas impedidas de licitar ou suspensas por órgãos estaduais).
- **Excluir investigações e acompanhamentos.** No Início, o menu **⋯** de cada investigação tem **Excluir investigação**. No Jornal, com um acompanhamento aberto, o menu **⋯** tem **Excluir acompanhamento** e **Temas e fontes**, que abre os temas e as fontes dele. As duas opções também ficam no fim de **Fontes**. Antes de apagar, o Voga diz o que vai junto: as fontes, os documentos ou notícias guardados (inclusive os favoritos), as promessas e as suas revisões, as sessões ao vivo com o áudio e as perguntas feitas. Os debates continuam na tela Debate, e os arquivos de dados oficiais baixados, que servem a todas as investigações, ficam. Enquanto uma sessão ao vivo ou um debate acompanha alguém da investigação, ela não pode ser excluída.

### Mudanças
- **A barra lateral aparece quando você abre algo** (uma investigação, o Jornal ou uma comparação) e mostra só o que faz sentido ali. Num acompanhamento de assunto, não aparecem Debate, Ao vivo, Promessas nem Mapa. A visão geral de cada investigação agora fica em **Visão geral**, e as notícias dela em **Notícias**. Para voltar ao painel, use **Início**.
- O antigo Feed, que juntava as notícias de todas as investigações, deu lugar ao **Jornal** (os acompanhamentos) e às **Notícias** de cada investigação.

### Correções
- Sites do governo que só aceitam conexões no padrão mais novo de segurança (TLS 1.3), como o portal de dados abertos de Minas Gerais, agora funcionam no macOS.
- Quando um servidor encerra a conexão antes de enviar um arquivo de dados oficiais, o Voga tenta de novo na hora, em vez de esperar a próxima coleta.

### Limitações conhecidas
- Em São Paulo, os valores publicados são os do instrumento jurídico (o convênio ou o contrato que paga a emenda), que pode incluir outros recursos além da emenda. O documento avisa isso, e o título da emenda não mostra valor pago.
- São Paulo e Bahia não publicam o CNPJ de quem recebeu: essas emendas ficam em **Documentos** e no **Perguntar**, mas não aparecem ligadas a empresas no Mapa.
- Só as notícias coletadas a partir desta versão trazem imagem: as que já estavam guardadas aparecem com o ícone do tipo e o site.
- O tamanho de cada investigação é uma estimativa e não inclui os arquivos de dados oficiais baixados, que são compartilhados por todas.
- As notícias que ligam e separam dois assuntos dependem do modelo de embeddings. Sem ele, a comparação mostra só o que vem dos registros.
- Goiás também publica as emendas estaduais, mas os CNPJs dos arquivos estão corrompidos e os dados pararam em julho de 2025; o estado fica de fora até isso ser corrigido. Outros estados entram quando publicarem arquivos de dados abertos que o Voga consiga ler.

## [0.2.0] - 2026-10-28

### Novidades
- **Um guia para montar a investigação.** Na primeira vez que você abre o Voga, e sempre que cria uma investigação em **Nova investigação**, um passo a passo explica cada escolha com exemplos de verdade: acompanhar um político ou um assunto, que nomes usar para achar as notícias certas (nome de urna, apelidos, homônimos), o que cada registro oficial traz (Câmara, Senado, ALESP, TSE, Portal da Transparência e prefeitura) e que outras fontes vale adicionar. Um exemplo com uma votação real (a isenção do Imposto de Renda até R$ 5 mil, PL 1087/2025) mostra como uma promessa é conferida.
- **Dados oficiais já na criação.** O guia procura cada pessoa nos registros oficiais logo depois de criada a investigação, para você conferir e vincular sem ir até **Fontes**.
- **Mais de uma pessoa ou tema de uma vez.** Dá para acompanhar várias pessoas (por exemplo, todos os candidatos a prefeito de uma cidade) ou vários temas já na criação.
- **O que esperar.** No fim, o guia mostra as buscas que já rodam sozinhas, quanto tempo leva a primeira coleta e perguntas para experimentar no **Perguntar**.

## [0.1.0] - 2026-10-14

### Novidades
- **Investigações.** Cada investigação junta quem ela acompanha, as fontes, o que foi coletado e as perguntas feitas. Você troca de investigação no topo da barra lateral.
- **Quem acompanhar.** Em **Fontes**, adicione pessoas, organizações ou temas, com outros nomes (nome de urna, apelidos). Cada um ganha buscas próprias de notícias e de vídeos no YouTube, que rodam sozinhas; uma página encontrada só entra se citar um dos nomes.
- **Fontes que o Voga confere sozinho.** Feeds RSS, páginas da web, canais e vídeos do YouTube. Cada fonte roda no seu ritmo (feeds a cada hora, buscas a cada seis horas ou por dia), e dá para rodar agora, pausar ou excluir. A fonte mostra quantos documentos trouxe, o que está na fila e o erro da última vez, quando houve.
- **Coleta educada.** O Voga se identifica, segue o robots.txt de cada site, espera pelo menos 2 segundos entre pedidos ao mesmo site e não busca de novo o que já tem.
- **Texto limpo.** De cada notícia ou página fica só o texto principal, com título, veículo, autor e data de publicação.
- **Vídeos pelas legendas.** De um vídeo do YouTube, o Voga guarda as legendas em português com o tempo de cada fala. No documento, clicar numa fala abre o vídeo naquele momento.
- **Dados oficiais.** Em **Fontes**, o botão **Dados oficiais** de cada pessoa procura o nome na Câmara dos Deputados, no Senado Federal e no TSE (eleições gerais de 2022 e 2026, e municipais de 2024 se você pedir). Você confere se é a mesma pessoa, já que há homônimos, e escolhe o que vincular; nada é vinculado sozinho.
- **Câmara dos Deputados.** Do deputado vinculado, o Voga traz o perfil, os discursos com a transcrição completa, os projetos que ele apresentou, cada votação nominal (como votou, sobre qual proposição e o resultado) e os gastos da cota parlamentar mês a mês, por tipo e por fornecedor. Tudo desde o início da legislatura atual (fevereiro de 2023), e depois só o que é novo.
- **Senado Federal.** Do senador vinculado: perfil, votações (inclusive quando a votação foi secreta ou ele estava ausente), projetos apresentados e discursos com o texto completo do site do Senado.
- **TSE.** Da candidatura vinculada: cargo, partido, número, coligação e resultado, e os bens declarados com o valor total. De candidatos a presidente, governador e prefeito, também a proposta de governo registrada no TSE, com o texto do PDF.
- **Fatos e conexões.** O que vem dos dados oficiais também é guardado como fatos ligados entre si: como a pessoa votou em cada votação e sobre qual projeto, quem apresentou cada projeto, a filiação partidária, as candidaturas e os gastos com cada empresa (pelo CNPJ). É a base do mapa de conexões que chega numa próxima versão.
- **Promessas e contradições.** A IA lê os discursos, vídeos, notícias e planos de governo das pessoas acompanhadas e anota cada promessa e declaração, com as palavras exatas e o link para o momento em que foram ditas. Depois procura nas votações, nos projetos e nos outros registros o que contradiz ou cumpre cada uma.
- **Você decide.** O que a IA encontra aparece em **Promessas** como sugestão, com a evidência, o motivo e a confiança. Só conta como contradição ou promessa cumprida o que você confirma; o que você rejeita não volta. Cada achado diz **de quem é o ato** ("Dito por" quem prometeu, e quem votou ou apresentou o projeto): do próprio político, de alguém do mesmo **partido**, de um partido da **coligação** dele na eleição, ou de **outra pessoa**. Só o ato do próprio político conta como contradição ou cumprimento dele; o do partido ou da coligação aparece como possível contradição do partido ou do grupo político, e no Mapa fica pontilhado. Nas votações e projetos, **Ver no site oficial** abre a página da Câmara ou do Senado, e **Votos de todos os deputados** mostra como cada deputado votou naquela sessão. Afirmações lidas errado podem ser removidas.
- **Visões por estado.** Filtre por promessas a revisar, contraditas, cumpridas ou ainda sem evidência, por pessoa e por tipo (promessas ou declarações).
- **Leitura pela IA opcional.** Em Configurações › **Coleta**, dá para desligar a leitura pela IA (útil com provedores pagos, em que cada documento lido custa requisições).
- **Ao vivo.** A nova tela **Ao vivo** acompanha um candidato enquanto ele fala: um debate, uma entrevista ou uma live tocando no computador (o Voga ouve o som do computador) ou um comício (pelo microfone). A fala vira texto na hora, neste computador, e cada afirmação que dá para checar (números, votos, projetos, gastos, o que alguém fez) é comparada com os registros da investigação, as votações e os projetos primeiro.
- **Fato ou fake, com a evidência.** Cada afirmação checada vira um cartão com as palavras exatas e o momento em que foram ditas, o registro que a confirma ou desmente e o motivo: **Possível fato**, **Possível fake**, **Possivelmente impreciso** (o número ou o contexto não batem) ou **Sem registro**. Sem um registro citado, a IA não dá veredito. É uma sugestão: só vira **Fato**, **Fake** ou **Impreciso** quando você confirma. Quando nada nos registros responde e há busca na web configurada, o Voga procura na web e guarda as páginas encontradas na investigação.
- **Quem está falando.** Num debate, o Voga separa as vozes e pergunta quem é cada uma ("Voz 2: quem é?"), com um trecho para ouvir. Só as falas das pessoas acompanhadas são checadas; as outras ficam em cinza. Com as suas respostas ele aprende a voz de cada pessoa e, nas sessões seguintes, a reconhece sozinho. Dá para corrigir uma fala atribuída à voz errada. O reconhecimento de voz é dado biométrico: só funciona com o seu consentimento (Configurações › **IA**), fica neste computador, e desligá-lo apaga as vozes aprendidas.
- **Debates, fora das investigações.** A nova tela **Debate**, na barra lateral, grava um debate ou uma entrevista entre quaisquer pessoas, sem escolher uma investigação. Diga quantas pessoas vão debater e o nome de cada uma: quem você já acompanha é reconhecido pelo nome (se estiver em mais de uma investigação, você escolhe qual), e quem ninguém acompanha ganha uma investigação própria na hora, que já começa a buscar notícias, vídeos e diários oficiais sobre a pessoa. Durante o debate, o Voga pergunta de quem é cada voz, oferecendo os debatedores, e checa o que cada um diz nos registros da investigação dessa pessoa (e na web, quando a busca na web está configurada). Cada debatedor tem o seu painel desde o início, com as respostas, afirmações e negações marcadas como possível fato ou fake e a evidência para você conferir antes de confirmar. Ao parar, a transcrição entra na investigação de cada debatedor. O debate precisa do reconhecimento de voz ligado.
- **Debate.** Na sessão, a visão **Debate** mostra um painel para cada debatedor e um para o **Entrevistador**. As perguntas do entrevistador ficam numeradas, e o que cada pessoa disse depois da pergunta 1, 2, 3 aparece como a sua **Resposta 1, 2, 3**, com as **Afirmações** e **Negações** dela ("nunca votei a favor", "isso é mentira") numeradas logo abaixo. Para indicar o entrevistador, responda "Entrevistador" quando o Voga perguntar quem é a voz. Um debatedor que você ainda não acompanha aparece pelo nome que você deu à voz, e o botão **Acompanhar** o adiciona em Fontes (numa sessão da tela Debate, ele entra no debate com a investigação dele, criada se ninguém o acompanha); daí em diante as afirmações dele também são encontradas, mesmo depois que a sessão acabou.
- **Checar quando quiser.** Desligue **Checar sozinho** (ao criar a sessão ou durante ela) e a IA só marca as afirmações e negações: você escolhe quais conferir nos registros com o botão **Checar**. Ajuda em debates com muita gente, em que checar tudo atrasaria. Uma afirmação **Sem registro** pode ser checada de novo depois.
- **A sessão fica guardada.** Cada sessão guarda o texto com quem disse cada fala, as checagens, o áudio (para ouvir de novo o trecho de cada afirmação) e as notas que você escrever durante ela. Ao parar, ela vira um documento da investigação: entra no **Perguntar**, e as promessas ditas nela aparecem em **Promessas**. Se o app fechar no meio, o que foi transcrito até ali fica salvo.
- **Transcrição e vozes em Configurações.** Em Configurações › **IA**, escolha o modelo de transcrição (Whisper Large v3 Turbo, o recomendado, ou o Whisper Small, para computadores sem GPU) e baixe o modelo de voz. Durante uma sessão, a IA atende primeiro as checagens: a leitura de fundo dos documentos espera a sessão acabar.
- **Mapa de conexões.** O novo **Mapa** mostra pessoas, partidos, empresas fornecedoras, candidaturas, projetos, votações, promessas e declarações, e o que liga cada um: filiação, autoria, votos, gastos, o que a pessoa disse e o que contradiz ou cumpre cada promessa (vermelho e verde; tracejado enquanto não foi revisado), explicados na legenda no canto do mapa. Passe o mouse para ver as conexões de um nó; um clique abre o painel do nó, com tudo o que se sabe dele, as conexões e o botão para abrir o registro. Conexões repetidas (um fornecedor pago todo mês) aparecem numa linha só, com quantas vezes e o total; aberta, cada uma mostra a data, o valor e **ver registro**, que leva ao documento oficial que a comprova. O tamanho de cada empresa, prefeitura ou fundo é proporcional ao total que recebeu (gastos de gabinete, emendas e contratos somados); os demais nós crescem com o número de conexões. Para continuar legível, as votações e os projetos aparecem quando estão ligados a uma afirmação; **Todas as votações** mostra o resto.
- **Dados públicos das empresas.** Cada empresa do Mapa (os fornecedores dos gastos, pelo CNPJ) ganha sozinha o cadastro da Receita (razão social, situação, atividade, município, data de abertura), os sócios, que aparecem no Mapa ligados a ela, e as sanções federais do CEIS e do CNEP (empresas proibidas de contratar com o poder público ou punidas pela Lei Anticorrupção), conferidas de novo todo dia. São dados abertos e gratuitos, sem chave. No painel da empresa, **Buscar dados públicos** consulta de novo na hora; uma empresa que só aparece como sócia de outra é consultada por esse botão.
- **Seguir links.** Os sites e feeds que você adiciona agora também levam às notícias do mesmo site que falam de quem você acompanha: o Voga segue esses links sozinho. Manchetes que não citam ninguém pelo nome passam pela IA, que escolhe as que interessam à investigação. O botão de corrente em cada fonte liga ou desliga isso.
- **Sugestões de busca da IA.** Uma vez por dia, a IA olha as promessas que ainda não têm nenhum registro que as cumpra ou contradiga e sugere buscas de notícias, vídeos ou na web para achá-los. As sugestões aparecem no Início e em **Fontes**, com o motivo, e só rodam se você aprovar; uma sugestão dispensada não volta. Também dá para pedir sugestões na hora.
- **Limites da descoberta.** Em **Fontes › Descoberta**, cada investigação tem seus limites por dia: quantas páginas vindas de links, quantos pedidos à IA e até quantos links de distância das fontes. A tela mostra o que já foi usado hoje. Dá para aprovar as sugestões da IA automaticamente, se preferir.
- **Busca na web (opcional).** Em Configurações › **Coleta**, conecte o Brave Search (com uma chave, que tem plano gratuito) ou um SearXNG. Cada pessoa e tema acompanhados ganham então uma busca na web, que também pode ser adicionada à mão em **Fontes**. Sem isso, as buscas de notícias e do YouTube continuam funcionando.
- **Diários oficiais municipais.** Cada pessoa acompanhada ganha uma busca nos diários oficiais de centenas de prefeituras, pelo Querido Diário. O Voga guarda os trechos que citam a pessoa, como uma emenda que chegou à cidade ou uma moção de apoio.
- **Homônimos à parte.** Em **Dados oficiais**, aparecem primeiro os registros com o mesmo nome de urna (ou o mesmo nome completo) de quem você procura. Quem só tem parte do nome, como "Ricardo Arruda Nunes" numa busca por "Ricardo Nunes", fica numa lista recolhida de nomes parecidos, e a prefeitura de um homônimo não é oferecida.
- **Desfazer um vínculo errado.** Excluir um registro oficial em **Fontes** (ou a pessoa) agora apaga também o que ele trouxe: os documentos, as conexões e o que ficou solto no Mapa. Notícias, vídeos e feeds continuam como antes: excluir a fonte não apaga o que ela coletou.
- **Propostas de governo de qualquer estado.** O TSE publica as propostas de todos os candidatos de um estado num só arquivo (o de São Paulo tem 1,4 GB). O Voga agora lê de dentro dele só o PDF do candidato, em segundos, e junta as partes quando a proposta tem mais de um PDF. Se preferir guardar o arquivo inteiro (para acompanhar muitos candidatos do mesmo estado), ligue **Baixar os arquivos completos de propostas de governo do TSE** em Configurações › **Coleta**.
- **Emendas parlamentares.** Em **Dados oficiais**, o Voga agora também encontra a pessoa no Portal da Transparência e traz cada emenda que ela destinou: onde, para qual área, os valores empenhados e pagos e os convênios que ela financiou. Não precisa de chave.
- **Quem recebeu cada emenda.** Cada emenda mostra as prefeituras, fundos e empresas que receberam o dinheiro (pelo CNPJ), quanto e até quando. No Mapa, a emenda aparece ligada a quem recebeu, e essas empresas ganham os dados da Receita, os sócios e as sanções como as outras.
- **Emendas Pix.** As transferências especiais (as "emendas Pix") do mesmo parlamentar vêm do Transferegov: qual cidade ou estado recebeu, para quê, quanto de custeio e de investimento, a situação e quanto o beneficiário diz ter executado no relatório de gestão.
- **Licitações e contratos da prefeitura.** Ao procurar um prefeito em **Dados oficiais** (com as eleições municipais de 2024), aparece também a prefeitura da cidade. Vinculada, o Voga traz do PNCP, dia a dia desde o início do mandato, as licitações (objeto, modalidade, valor estimado, situação) e os contratos (fornecedor, objeto, valor, vigência e a emenda que o pagou, quando informada) de todas as secretarias, subprefeituras e fundos da prefeitura. No Mapa, a prefeitura aparece ligada a quem a chefia e às empresas que ela contratou e que já estão na investigação (fornecedores de um deputado, quem recebeu uma emenda, sócios): é aí que o dinheiro se cruza. Os outros contratos ficam em **Documentos** e no **Perguntar**.
- **ALESP.** Deputados estaduais de São Paulo também podem ser vinculados em **Dados oficiais**: o Voga traz o perfil, os projetos que eles apresentaram e os gastos de gabinete mês a mês, por fornecedor.
- **Redes sociais.** Adicione o perfil de alguém no Bluesky ou no Mastodon em **Fontes**: cada postagem vira um documento, e a IA lê as postagens em busca de promessas e declarações.
- **Perguntar sobre o mandato.** O Perguntar entende votações, discursos, projetos, gastos e candidaturas: dá para perguntar como alguém votou num projeto, o que defendeu em plenário ou quanto gastou com divulgação, e a resposta cita o registro oficial.
- **PDFs.** Páginas e fontes que levam a documentos em PDF agora têm o texto coletado.
- **Fontes oficiais primeiro.** Registros publicados pelas próprias instituições (votações, projetos, discursos no Congresso, gastos, emendas, contratos, licitações, dados do TSE e diários oficiais) são a fonte primária e aparecem marcados como **oficial** em **Documentos**. Notícias, vídeos e postagens são secundárias: o Perguntar cita os registros oficiais primeiro e, quando uma notícia diz outra coisa, segue o registro e avisa da diferença; a IA também procura primeiro nos registros oficiais o que cumpre ou contradiz cada promessa.
- **Documentos e busca.** Em **Documentos**, tudo o que foi coletado, do mais recente ao mais antigo, com filtro por tipo (notícias, vídeos, discursos, votações, projetos, gastos, candidaturas…) e uma busca que acha tanto palavras exatas (nomes, números de projetos) quanto o sentido do que foi escrito.
- **Interesses, não só política.** Ao criar uma investigação, escolha **Interesse** para acompanhar qualquer assunto: o tratamento de uma doença, uma tecnologia, uma empresa, um mercado. Cada tema ganha buscas próprias de notícias e de vídeos, pelas palavras soltas (não precisam aparecer exatamente assim no texto), e você pode juntar os feeds RSS que quiser. Interesses não têm dados oficiais, Promessas nem Mapa, e a IA não gasta tempo procurando promessas neles; as buscas que ela sugere partem do que você marcou com **Mais disso**. Uma investigação já criada muda de tipo em **Fontes › Tipo de investigação**.
- **Jornal.** O novo **Jornal** é o seu jornal da manhã: as notícias, artigos, vídeos e postagens de todas as investigações num lugar só, separados por dia, do mais novo ao mais antigo, ou dos mais relevantes da semana. No topo, os **Destaques** das últimas 24 horas que você ainda não leu. Filtre por investigação, veja só os não lidos ou os favoritos e marque tudo como lido.
- **Relevância que aprende.** Cada notícia ganha uma nota de quanto ela tem a ver com o assunto da investigação (o nome, a descrição e os temas e pessoas acompanhados), calculada neste computador, sem gastar pedidos à IA. **Mais disso** e **Menos disso**, no Jornal ou no documento, ensinam o Voga: o que se parece com o que você gostou sobe, e o que se parece com o que você dispensou desce.
- **Perguntar.** Faça perguntas sobre a investigação e receba respostas só com base no que foi coletado, com cada afirmação ligada à fonte (e ao minuto do vídeo). Quando nada responde, o Voga diz que não encontrou, em vez de inventar. As perguntas anteriores ficam guardadas.
- **IA neste computador.** O Voga lê, analisa e responde com modelos que rodam no próprio computador, sem servidor nenhum e sem enviar para fora o que você coleta. Na primeira vez, a tela inicial oferece baixar os modelos (de 2 a 3 GB, conforme a memória do computador: o Qwen 3.5, que lê e responde, e o BGE-M3, da busca), com o progresso de cada download.
- **Sua IA, se o computador for modesto.** Em Configurações › IA, **Conectar sua IA** liga o Voga à IA que você já usa: OpenAI (ChatGPT), Google Gemini, Claude, Groq, DeepSeek, OpenRouter, Claude Code ou um servidor compatível com OpenAI. Cole a chave, e o Voga pergunta ao provedor quais modelos ele oferece e já escolhe um para cada uso: respostas e análise, a busca (OpenAI e Gemini) e a transcrição das sessões ao vivo (OpenAI e Groq). O que o provedor não faz continua neste computador, e dá para trocar cada escolha. Num computador com pouca memória ou sem GPU, a tela inicial recomenda conectar uma IA antes de baixar os modelos integrados, que continuam sendo o padrão.
- **Escolha da IA.** Em Configurações › **IA**, você troca o modelo integrado por um menor ou mais rápido, baixa outros e apaga os que não usa. Se preferir, use um servidor Ollama (neste computador ou na rede local), Claude, OpenAI, OpenRouter, Groq, um servidor compatível com OpenAI ou o Claude Code, para responder ou para a busca. O botão **Testar** confere se o modelo responde. As chaves de API ficam só neste computador.
- **Período de avaliação e licença.** Os recursos com prazo (Perguntar, Mapa, Descoberta automática e Fontes oficiais) funcionam durante a avaliação; depois, uma chave os libera. A barra lateral mostra quantos dias faltam.
- **Aparência e atualizações.** Temas claro, escuro e neon, janela translúcida no macOS, e procura de novas versões ao abrir e pelo menu da barra de menus.

### Limitações conhecidas
- O Voga não entra com login no YouTube. Quando o YouTube pede login para mostrar as legendas, o vídeo fica só com a descrição e um aviso. Discursos no Congresso não dependem disso: vêm das notas taquigráficas oficiais da Câmara e do Senado.
- PDFs escaneados (só imagem) não têm texto para ler.
- A prestação de contas de campanha (quem doou para cada candidato) ainda não é coletada: o TSE só a publica num arquivo nacional de mais de 500 MB.
- A primeira coleta de um deputado traz cerca de mil registros e leva alguns minutos; as seguintes trazem só o que é novo.
- O Voga não guarda CPF, título de eleitor nem e-mail dos candidatos, mesmo quando o TSE os publica.
- O Diário Oficial da União não é coletado: o site da Imprensa Nacional não permite coleta automática (robots.txt).
- X, Instagram, Facebook e TikTok não publicam feeds. Para segui-los, é preciso o endereço de um feed gerado por um RSSHub.
- Pagamentos de emendas a pessoas físicas aparecem só como total e quantidade, sem os nomes.
- De emendas pagas a muitas empresas, o Mapa mostra as 30 que mais receberam; o documento da emenda lista todas.
- Na prefeitura, entram os órgãos que publicaram alguma licitação no PNCP na cidade; um órgão que só assina contratos sem publicar licitação fica de fora até publicar uma. Aditivos de contrato ainda não são acompanhados.
- A primeira coleta de uma prefeitura grande leva horas: o PNCP limita os pedidos, e o Voga traz dois meses do mandato por hora até alcançar o dia de hoje.
- A busca de notícias de um interesse procura em português, no Brasil. Para acompanhar o que sai em inglês (revistas científicas, sites de tecnologia), adicione os feeds RSS deles em **Fontes**.
- As emendas estaduais da ALESP ainda não são coletadas.
- Na ALESP, só os deputados no mandato atual aparecem, e as votações em plenário não são publicadas por deputado.
- O Querido Diário às vezes fica fora do ar; a busca é tentada de novo na próxima vez.
- A busca de notícias usa o feed do Bing, cujos termos permitem só uso pessoal e não comercial.
- Com os modelos integrados, a primeira leitura de muitos discursos e vídeos pela IA leva um tempo e acontece em segundo plano. No Windows e no Linux, eles usam só o processador nesta versão, o que é mais lento.
- Trocar o modelo da busca faz o Voga indexar de novo todos os documentos, em segundo plano.
- Páginas encontradas seguindo links ou pelas buscas sugeridas só são guardadas se citarem alguém acompanhado pelo nome. Um texto que fala só do partido ou do projeto, sem o nome, fica de fora.
- A IA só atribui afirmações às pessoas acompanhadas, e só quando as palavras citadas estão no texto; mesmo assim pode errar, por isso tudo começa como sugestão.
- Votações de procedimento (requerimentos de urgência, de retirada de pauta, destaques) não são usadas como evidência: o "sim" ou "não" nelas não diz a posição da pessoa sobre o assunto.
- Com modelos locais menores, a IA às vezes liga uma afirmação a um projeto parecido mas diferente; um modelo maior (ou o Claude) erra menos.
- Notícias citam o que alguém disse com as palavras do jornalista: a IA só registra o que o texto atribui diretamente à pessoa.
- De empresas com mais de 10 sócios e diretores (bancos, grandes sociedades anônimas) aparece só quantos são, para o Mapa continuar legível.
- A Receita publica o CPF dos sócios mascarado, e o Voga não guarda nem esses dígitos. O mesmo sócio é reconhecido em empresas diferentes pelo nome junto com o documento mascarado; dois homônimos com os mesmos dígitos visíveis seriam tomados pela mesma pessoa.
- As sanções conferidas são as do CEIS e do CNEP (federais, com registros de estados e municípios que os alimentam); listas próprias de estados e prefeituras não entram.
- A marca do Voga é provisória.
- **Ao vivo** ouve o som do computador só no macOS 14.2 ou mais novo e no Windows; no Linux, só o microfone. No primeiro uso, o modelo de transcrição recomendado tem 547 MB e o de voz, 25 MB.
- Sem GPU, a transcrição e as checagens ao vivo podem ficar alguns segundos atrás da fala; o Whisper Small acompanha melhor no processador.
- A checagem vale o que os registros da investigação (e a web, quando configurada) cobrem: uma estatística geral sem registro fica como **Sem registro**.
- Vozes falando ao mesmo tempo, ou parecidas, podem ser confundidas; corrija a voz de uma fala clicando no nome dela.
- Com um provedor de IA na nuvem, os trechos que o Voga lê e pergunta (e o áudio das sessões ao vivo, quando ele transcreve) vão para os servidores dele, sob os termos e os custos dele. A separação de vozes continua sempre neste computador.
