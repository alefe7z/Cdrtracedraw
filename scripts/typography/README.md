# Oficina de fontes do CD Draw

No aplicativo, abra **Tipografia → Hub de tipografia**. A família é a face normal ou a mais próxima encontrada. Se a família inicial estiver indisponível, confira o nome mostrado no seletor. O Hub inclui Selawik. Digite até 256 caracteres. A prévia se ajusta à janela. Tamanho em pontos e espaçamento em milésimos de em controlam as dimensões reais do vetor. O avanço inclui espaços e pode diferir da caixa visível. Os eixos aparecem apenas em fontes variáveis. O inspetor mostra o início de cada agrupamento de texto, que pode corresponder a uma ligadura. O diagnóstico refere-se à amostra atual. As métricas de referência usam a instância padrão.

**Inserir curvas** cria um caminho preto centralizado na página. **Copiar SVG** fornece texto SVG de contornos na área de transferência. **Aplicar só a família** usa a operação de texto existente. As opções de eixos, espaçamento e OpenType do Hub ficam na prévia e nas saídas vetoriais. Use o painel de texto para editar texto nativo.

## Construir uma fonte Regular experimental

O aplicativo funciona sem Python. Para usar os utilitários opcionais na raiz do repositório, prepare um ambiente Python com FontTools 4.61.1 e Brotli 1.2.1 para WOFF2. Não é necessário instalar as fontes geradas.

1. Prepare desenhos próprios ou com licença para conversão. Para usar **Copiar SVG**, componha um glifo por vez e salve o texto copiado como SVG. Para desenhos externos, use SVG simples com viewBox e elementos path fechados, sem grupos, estilos ou transformações.
2. Salve por código Unicode, por exemplo letras A e B em `letras/U+0041.svg` e `letras/U+0042.svg`. Use caixas consistentes com a linha de base na borda inferior.
3. Execute os comandos a seguir. O script se recusa a sobrescrever saídas existentes.

```sh
python3 scripts/typography/build_family.py letras "Minha Familia" saida --formats ttf otf woff woff2
python3 -m unittest discover -s scripts/typography
```

O protótipo normaliza cada viewBox para 700 unidades de altura, em 1000 por em, com margens laterais de 50 unidades. Gera espaço e .notdef. Não modela automaticamente descendentes, classes de kerning, ligações, hinting ou mestres variáveis. Verifique os contornos e direitos de distribuição antes de publicar uma fonte. Inspecione os arquivos em FontForge ou importe os desenhos individuais em um editor compatível com SVG.

## Conferência independente

Em Linux com FreeType e HarfBuzz instalados como bibliotecas compartilhadas e FontTools no Python, rode `python3 scripts/typography/check_proof.py` para obter o avanço de referência. Para conferir uma fonte própria, passe `--font saida/MinhaFamilia-Regular.ttf --text ABBA`. O script compara os mapas Unicode de FreeType e FontTools e mede o avanço pelo HarfBuzz em configuração padrão. Não usa os efeitos ou espaçamentos personalizados do Hub.

## Abrir, variar e exportar no Hub

1. Acesse **Tipografia → Arquivos de fonte → Abrir fonte**. TTF e OTF abrem diretamente. Em TTC e OTC selecione a face pelo número. WOFF e WOFF2 são descompactados localmente. O limite do arquivo é 64 MiB. A abertura mantém a fonte na sessão do Hub, sem instalação global. Aplicar a família ao texto requer usar uma fonte disponível no catálogo do aplicativo.
2. Em **Composição**, escolha os eixos da fonte variável, se existirem. Volte a **Arquivos de fonte** e marque **Fixar eixos atuais** para gerar uma instância estática. Sem essa opção, a exportação normal preserva a variabilidade. Os ajustes de composição, como tracking, pertencem à amostra.
3. Para criar um subconjunto, marque **Só caracteres da amostra**. Glifos auxiliares de composição podem permanecer. Para gerar outra família, use até 40 letras latinas sem acentos, números e espaços, começando por letra. Verifique o licenciamento da origem, inclusive nomes reservados. O comando de remoção de hinting pode afetar a legibilidade em tamanhos pequenos e remover tabelas não suportadas pelo processo de subconjunto.
4. Escolha TTF/OTF para um contêiner nativo, ou WOFF/WOFF2 para web. O tipo de contorno define a extensão nativa. Cada exportação extrai uma face, sem recriar a coleção. Use um novo nome de arquivo. Cancelar a caixa de gravação descarta o resultado.

O auxiliar `font_io.py` é integrado ao executável como texto e executado sob demanda em processo local com Python isolado. A leitura de TTF/OTF/TTC/OTC e a cópia de uma fonte simples sem ajustes funcionam sem Python. As demais operações de conversão requerem Python acessível pelo aplicativo como `python3` (Linux/macOS) ou `python` (Windows). Instale as dependências no mesmo ambiente usado ao iniciar o CD Draw. O modo isolado ignora PYTHONPATH e pacotes do usuário. Para conferir o ambiente, use `python3 -I -c "import fontTools, brotli"`. O auxiliar recebe bytes pela entrada padrão, sem acesso a serviços remotos. Abra somente fontes de origem confiável.

Para testar todas as conversões em ambiente separado no Linux, execute na raiz do repositório.

```sh
python3 -m venv .venv-typography
. .venv-typography/bin/activate
python3 -m pip install -r scripts/typography/requirements.txt
python3 -m unittest discover -s scripts/typography
```

## Tipografia → Criar fonte

1. Desenhe letras em curvas fechadas, retângulos, elipses ou polígonos. Converta traços em contornos, combine vazados e confira a direção dos contornos. Cores, efeitos e espessuras não fazem parte da fonte. Agrupe as peças de cada letra para trabalhar em lote.
2. Selecione os desenhos da mesma linha. Digite por exemplo ABC e clique em **Associar seleção**. A ordem é da esquerda para a direita pelo limite esquerdo. Para uma única letra todos os objetos selecionados passam ao mesmo glifo. Uma nova associação para uma letra existente substitui o desenho, mantendo suas métricas.
3. Clique na letra para ver o desenho. A altura inicial é 700 em 1000 unidades, com 50 em cada margem. Para um g com descendente, experimente altura 700 e linha de base −200. A altura se aplica ao desenho inteiro e o deslocamento posiciona a borda inferior. Para alterações vetoriais, copie para a página, ajuste os nós e associe de novo.
4. Use pares separados por espaço como `AV=-80 WA=-50`. Para `fi=ﬁ`, associe antes os três caracteres f, i e ﬁ (U+FB01). Os campos aceitam caracteres literais. Nome de família com até 43 caracteres ASCII, começando por letra e usando letras, números e espaços. O estilo é Regular. Espaço e .notdef são automáticos.
5. **Salvar projeto** grava o alfabeto em .cdfont (JSON de até 8 MiB). Salve antes de sair. O documento .tdraw não inclui o alfabeto. As setas de histórico da oficina são independentes do desfazer da página. **Testar no Hub** compila uma cópia TTF e a carrega como fonte local. Volte à aba Criar fonte para exportar.
6. Instale as dependências acima no Python que inicia junto com o CD Draw. Para SFD, instale à parte o [FontForge](https://fontforge.org/) de uma origem confiável e confira `fontforge -version` no PATH. A conversão usa uma cópia TTF temporária. Curvas cúbicas podem ser aproximadas por quadráticas. O SFD é editável no FontForge. O CD Draw reabre o .cdfont. Não abra fontes nem projetos de procedência desconhecida.

A prévia da letra mostra o desenho isolado. Use Testar no Hub para verificar métricas e composição após alterações. Teste uma cópia da fonte antes de distribuí-la. O fluxo não cria mestres variáveis, fontes coloridas, classes de kerning ou hinting automático.

Para experimentar, abra [Matriz.cdfont](Matriz.cdfont) em **Abrir projeto**. São 26 maiúsculas, 26 minúsculas, 10 números, 32 sinais e as letras Þ e þ em módulos quadrados. Clique em **Testar no Hub** e digite `CD DRAW 2026`. Para modificar o A, volte a Criar fonte, escolha A, copie para a página, edite e associe novamente.

## Oficina de glifos e mestres

No desktop, use `python3 -m pip install -r scripts/typography/requirements-studio.txt` no mesmo ambiente virtual que inicia o CD Draw. O Python do aplicativo usa `-I`. Para confirmar o ambiente, execute `python3 -I -c "import fontTools, brotli, pathops, glyphsLib, ufoLib2, PIL"`. Para **TTF AutoHint** e **SFD**, mantenha o executável oficial `fontforge` no PATH. Em Windows use `python` no lugar de `python3`.

### Editar uma cópia

1. Abra a fonte no Hub. Ajuste os eixos se necessário. Na aba **Criar fonte**, salve o projeto atual e expanda **Oficina de glifos e mestres**.
2. Digite os caracteres desejados ou limpe o campo para considerar todos os caracteres imprimíveis com desenho. **Extrair da fonte aberta** cria um novo projeto de contornos a partir da face e eixos ativos. A importação tem limite de 8192 desenhos e 8 MiB de projeto. Para alfabetos grandes, trabalhe por subconjuntos.
3. **Importar SFD, UFOZ, Glyphs ou PNG** aceita registros SplineSet simples em SFD, um UFO compactado em formato UFOZ ou o mestre selecionado de um .glyphs. Para PNG digite exatamente um caractere. O conversor binariza sobre branco e gera retângulos por sequência horizontal de pixels, até 256 × 256, com entrada de até 2048 × 2048. Use para desenho modular de alto contraste.
4. A importação substitui o alfabeto da oficina e cria uma cópia chamada Studio Copy. Salve com novo nome. As tabelas OpenType originais, componentes, caracteres sem desenho, camadas extras e instruções antigas não são preservados nessa reconstrução. SFD com referências complexas, outras camadas ou curvas especiais pode perder formas. Confirme os direitos de edição e preencha os metadados. Não importe arquivos externos sem conhecer a procedência.
5. Clique na miniatura para editar métricas e conferir as guias visíveis de −200, 0, 500 e 700. A prévia enquadra o contorno e pode ocultar guias fora da área. **Copiar para a página** envia o desenho ao editor de nós. Selecione o resultado e use **Associar seleção**. Confira a prova compilada após cada mudança.

### Operações em lote

- No campo **Caracteres**, digite as letras a modificar. Deixe vazio para aplicar margens, união ou estilos a todo o alfabeto. Operações substituem a cópia em edição e mantêm o histórico em memória. Salve versões em arquivos separados.
- **Ajustar margens** usa 12% da largura com limites de 20 e 85 unidades. **Kerning óptico** aceita pares separados por espaços como `AV WA To`. Sem texto usa 14 pares candidatos. O cálculo compara perfis de tinta em linhas espaçadas de 25 unidades. Preserva pares existentes. Verifique os resultados na prova.
- **Gerar acentos** usa as letras de destino, por exemplo `ÁÇÕ`. Mantenha as bases A, C e O no projeto. Vazio aplica uma lista latina predefinida. Os sinais são geométricos e devem ser revisados.
- **Negrito**, **Fino** e **Unir contornos** usam Skia PathOps. O traço de 36 unidades pode fechar vazados ou apagar regiões finas. **Inclinado** aplica cisalhamento de 0,21 e **Condensado** escala horizontal de 78%. Não atribuem metadados de estilo automaticamente.
- Na letra escolhida use o seletor RGB ou **+ COLR** para atribuir cor e **− COLR** para remover. Exporte **TTF COLR** para cores sólidas COLR v0 e CPAL. Prova simples do Hub em monocromia. **TTF AutoHint** usa AutoHint e AutoInstr do FontForge.
- **Instalar fonte** exige marcar a confirmação e clicar. Instala o TTF Regular do projeto atual no perfil do usuário, independentemente do formato escolhido para exportação. O caminho é exibido ao final. Reinicie o aplicativo. Para desinstalar use a gestão de fontes do sistema. Para fontes variáveis ou coloridas, exporte o arquivo e use o instalador do sistema.

### Testar uma família variável

1. Abra [Matriz-900.cdfont](Matriz-900.cdfont) e clique **Fixar mestre 900**. O mestre é uma cópia em memória que se mantém ao trocar de projeto na mesma sessão.
2. Abra [Matriz.cdfont](Matriz.cdfont) como mestre 400. Digite `AV` para comparar as miniaturas de cada letra com o mestre fixado. A comparação ajusta cada desenho à caixa visível. Salve cada mestre em seu próprio arquivo.
3. Exporte **TTF Variable** para o eixo contínuo wght de 400 a 900. Para uma versão estática escolha **TTF wght**, ajuste o controle para 650 e exporte. Reabra o TTF variável no Hub e use o eixo da aba Composição.
4. Os dois mestres devem ter os mesmos caracteres, a mesma ordem de contornos e pontos compatíveis. Refaça manualmente o desenho incompatível. Operações booleanas podem alterar a topologia. A verificação estrutural não detecta mudanças na intenção ou na ordem visual dos pontos.

### Versões, comparação e edição seletiva

- Em **Versões no projeto**, informe um nome e clique **Gravar versão**. Depois use **Salvar projeto**. Até 12 versões ficam no .cdfont, respeitando o limite total de 8 MiB. **Restaurar** troca o estado atual e mantém a lista. O mestre 900 fixado e as referências de comparação não entram nas versões.
- Para comparar duas famílias, abra a primeira no Hub, use **Comparar fontes e trocar contornos → Fixar fonte atual**, abra a segunda e clique **Atualizar comparação**. O texto e o tamanho vêm da amostra atual. Os eixos da primeira fonte são os que estavam ativos quando foi fixada. As prévias se ajustam separadamente. Compare os avanços numéricos em milímetros.
- Para manter a maior parte de uma fonte TrueType estática monocromática, abra a fonte base no Hub, carregue ou desenhe as letras na oficina e informe apenas os caracteres a substituir em **Caracteres**. Confira o nome da fonte aberta no topo, principalmente depois de testar uma prova. **Exportar cópia TTF modificada** troca os contornos e avanços daqueles caracteres na fonte aberta, sem aplicar nome, licença, cores ou novas regras do projeto. Salve em outro arquivo. O comando remove instruções dos glifos alterados e tabelas DSIG, hdmx, LTSH e VDMX se presentes. Glifos compostos e códigos que compartilham o mesmo glifo podem mudar indiretamente. Confira referências, métricas verticais, âncoras, licenças e nomes antes de distribuir. Para fontes variáveis os eixos são fixados e a saída é estática. Fontes coloridas não são aceitas nessa operação.

### OpenType e instruções manuais

- Nos campos Entrada e Saída use letras já desenhadas. Para ligadura, digite `fi` e `ﬁ` e clique **+ liga**. Para alternativas, digite uma letra e as opções de destino e clique **+ salt**. A oficina mostra miniaturas dos dois lados. Revise ou retire regras nos campos de texto. A visualização das alternativas compiladas depende de suporte a salt no leitor final.
- **Classes** recebe grupos como `AV/TO=-50`. Isso ajusta os quatro pares de um grupo com o outro. Separe regras por espaços e evite classes conflitantes.
- **Grade TTF** aceita `A=x0,y1` para arredondar os pontos 0 e 1 nos eixos x e y por instruções TrueType MDAP. Índices começam em zero no glifo compilado, com curvas quadráticas, e podem mudar ao editar. Use apenas com a saída TTF e verifique os pontos em um inspetor externo. Não aceita bytecode livre. Para OTF esvazie o campo. Para hinting automático use **TTF AutoHint** sem instruções manuais.

## Prancheta e recursos avançados

### Preparar o ambiente

Na raiz do repositório, use Python 3.12 com venv e pip. O comando abaixo baixa as distribuições binárias das 46 versões de `studio.lock`, grava somas SHA-256, instala a partir da pasta local, executa pip check e confere os módulos. Escolha diretórios novos. Use distribuições compatíveis com o mesmo sistema, arquitetura e versão Python do destino.

```sh
python3 scripts/typography/runtime.py --package work/font-wheels --setup work/font-runtime
```

Para preparar outra máquina sem rede, leve a pasta font-wheels íntegra e os scripts. Execute `python3 scripts/typography/runtime.py --wheels work/font-wheels --setup work/font-runtime`. O comando mostra o caminho absoluto de CD_DRAW_PYTHON. Configure essa variável no ambiente do CD Draw ou passe `--launch CAMINHO_DO_EXECUTAVEL` durante a configuração. Em Windows use `py -3.12` no lugar de `python3`. FontForge e o próprio Python precisam estar disponíveis separadamente. Se faltar um pacote binário, o instalador interrompe a operação. Verifique a procedência do pacote e do arquivo de somas antes de instalar. As somas detectam alterações posteriores ao download, não autenticam o fornecedor.

### Desenhar e testar

- **Tipografia → Criar fonte** abre a grade lateral quando há espaço. Em telas estreitas ela fica acima da prancheta. Selecione uma letra e marque **Arrastar nós**. Mova os pontos azuis, inclusive os de controle das curvas. O programa recalcula as margens e a altura. Para inserir ou excluir nós e trabalhar com zoom, use Copiar para a página, o editor vetorial e Associar seleção.
- **Parágrafo e ajuste visual de pares** aceita um par desenhado no projeto, como AV. Arraste horizontalmente para mudar o valor. Digite texto na caixa abaixo para visualizar linhas com quebra automática. A prévia direta usa contornos e pares explícitos. Para conferir a composição OpenType use Testar no Hub.
- **Fontes instaladas e favoritas** pesquisa as famílias disponíveis ao programa. Marque as preferidas para trazê-las ao início da lista da sessão. A escolha afeta a fonte de referência, sem substituir o projeto.
- Em **Oficina de glifos e mestres**, **Todos os pares** estima até 128 × 128 combinações. Digite um subconjunto de letras em Caracteres para limitar o lote. Pares já registrados são mantidos. Para **Compor marcas Unicode** forneça desenhos separados da base e das marcas combinantes. Vazio procura decomposições canônicas das classes 202, 220 e 230. Exemplo para Á, desenhe A e U+0301. A composição centraliza marcas e requer revisão óptica.
- JPEG usa traçado de curvas VTracer. Para PNG marque **Traçar curvas do PNG** ou conserve a vetorização modular antiga. Digite uma letra de destino. Use imagens de alto contraste até 16 megapixels e 8 MiB, com tinta escura sobre fundo claro. A imagem é reduzida a até 1600 pixels por lado. A importação cria um projeto novo.
- **Metadados OpenType** grava nome do fabricante, descrição, direitos e endereços. Campos preenchidos também atualizam esses registros na cópia modificada. A troca seletiva de contornos aceita TTF e OTF CFF/CFF2 em cópias monocromáticas. Não transfere instruções dos glifos substituídos. Evite sobrescrever a original.

### Exportar

- Com o mestre 900 fixado, ative **wdth**. TTF Variable usa os dois desenhos de peso e deriva mestres estreitos por compressão horizontal a 75%. TTF wght / wdth fixa os dois valores dos controles. O intervalo é 400–900 para peso e 75–100 para largura. A largura sintética não equivale a mestres estreitos desenhados à mão.
- **Camadas coloridas e SVG** aceita uma definição por espaço ou linha. `A=A:0066FF,B:FF5500` desenha o contorno de A em azul e o de B em laranja, por cima, usando a mesma origem. Cada camada precisa de um glifo no projeto. Selecione COLR + para COLR v0 com CPAL ou SVG para tabela SVG dentro de uma fonte TTF. Para um emoji individual use o caractere Unicode como base. Não há composição automática de sequências ZWJ. O leitor de destino precisa suportar o formato.
- **FontBakery JSON** executa o perfil universal sobre uma TTF Regular temporária construída a partir da oficina, com rede desativada nas verificações. Clique em Exportar e salve o JSON. Examine FAIL, WARN, ERROR e SKIP. Receber o relatório só confirma execução. Nenhum resultado equivale a certificação. [Resumo da amostra Matriz](../../docs/agents/handoffs/2026-12-25-font-audit.json).

## Produção e revisão dos contornos

- **Hinting visual TrueType**. Selecione um glifo e clique em **Calcular pontos**. Escolha X ou Y. Clique nos pontos azuis para alinhar à grade e nos laranja para retirar a instrução do eixo ativo. Passe o mouse para conferir índices e coordenadas. Os índices são da compilação quadrática, não dos nós brutos da prancheta. Alterou a forma ou as métricas? Recalcule e revise as instruções já salvas antes de gerar a TTF.
- **Tabelas e dados técnicos**. Um ajuste por linha na forma `hhea.lineGap=40`. A lista aceita OS/2.usWeightClass (1–1000), OS/2.usWidthClass (1–9), OS/2.sTypoAscender, OS/2.sTypoDescender, OS/2.sTypoLineGap, hhea.ascent, hhea.descent, hhea.lineGap, post.italicAngle (−90 a 90), post.underlinePosition e post.underlineThickness. São inteiros. **Exportar tabelas da fonte aberta** salva TTX para inspeção. A importação de XML externo não faz parte do editor.
- **Largura independente**. Fixe o peso 900 normal, ative wdth e carregue cada projeto estreito separadamente. Use **Fixar 400 × 75** e **Fixar 900 × 75** nas respectivas versões. Volte ao desenho 400 normal antes de exportar. Mantenha caracteres, número, ordem e tipos de pontos compatíveis nos quatro projetos. **Largura automática** descarta as duas referências estreitas da sessão. Cada mestre deve ser salvo em seu próprio .cdfont.
- **Mestre Glyphs** escolhe o mestre a importar pelo número a partir de 1. O leitor SFD expande Refer com transformações afins no contorno principal. Ele rejeita ciclos e limita profundidade e quantidade de referências. Não reconstrói todas as camadas nem os scripts do editor original.
- **Sequências com ZWJ**. Em OpenType, use **+ ZWJ** entre os caracteres da entrada e informe um glifo de destino existente. Ao compilar liga, o Studio inclui U+200D com avanço zero. O leitor de destino deve suportar a sequência e as substituições.
- Os arquivos Matriz têm 96 desenhos e duas posições de espaço automáticas, U+0020 e U+00A0. [Resultados da revisão dos dois mestres](../../docs/agents/handoffs/2026-12-26-matriz.json). O relatório da seção anterior é o diagnóstico histórico.
- O empacotador passa `--require-hashes` ao pip tanto na coleta quanto na instalação. Confira o arquivo studio.lock de uma revisão confiável. A lista inclui as somas SHA-256 dos wheels publicados no PyPI para as versões fixadas. Alterações de versão exigem revisar as novas somas. O processo auxiliar tem limite de 180 segundos, saída binária de 64 MiB e mensagens de erro de até 64 KiB. Essas medidas não isolam completamente fontes desconhecidas.

## Edição de produção

1. Em **Criar fonte**, fixe o mestre pesado e, opcionalmente, os dois estreitos. Volte ao desenho base e escolha um caractere. Em **Editar mestres juntos**, ative **Arrastar nós** na prancheta e edite os desenhos e métricas em cada painel. Salve cada mestre separadamente. O desfazer dos mestres é independente.
2. Abra uma fonte variável monocromática no Hub. Em comparação de fontes, ative **Preservar eixos da fonte** e **Interpolar os desenhos dos mestres fixados**. O desenho base ocupa a posição padrão da fonte, o pesado ocupa o máximo de wght e os estreitos ocupam o mínimo de wdth. Fora desses intervalos a substituição conserva a forma base no eixo correspondente. Exige topologia compatível, gvar ou CFF2 com VarStore. Revise visualmente a ordem dos nós e os avanços originais. Sem interpolação, vale o modo fixo anterior.
3. **Histórico do glifo** mostra os estados anteriores por caractere na sessão, até 128 registros compartilhados. Grave versões do projeto para conservação permanente. **Gerar âncoras** constrói mark para marcas combinantes 202, 220 e 230 e init, medi, fina e isol quando há letras e respectivas formas de apresentação Unicode. As âncoras são estimativas, revise o resultado no Hub.
4. **Editor técnico de tabelas e bytecode** opera na face aberta no Hub. Informe a tag com quatro caracteres, por exemplo OS/2, ou escolha glifo TrueType com um caractere em Caracteres, prep ou fpgm. Clique em **Ler da fonte aberta**, edite hexadecimal ou assembly e exporte uma cópia. Cada operação edita um alvo. Para acumular mudanças reabra a cópia. Limites de 256 KiB por tabela, 65.535 bytes de programa e 1 MiB de texto. DSIG é descartada. Nunca instale ou distribua saídas sem verificar pilha, maxp, métricas, programas e tabelas dependentes em ambiente isolado. A verificação de leitura não executa as instruções.
5. O auxiliar Python iniciado pelo aplicativo carrega worker_guard.py. Eventos Python de rede e algumas operações de sistema são recusados. Linux aplica limites adicionais de CPU, memória virtual e tamanho de arquivo. Isso não isola bibliotecas nativas ou subprocessos externos. Use arquivos confiáveis.

## Reabrir uma família e trabalhar com outros sistemas de escrita

**Salvar projeto** grava no .cdfont as revisões recentes dos glifos da base, até 128 no total e 8 MiB de registros, com prioridade para as mais recentes. Ative **Incluir mestres fixados** para guardar também os três espaços de mestres e a opção de largura no arquivo. Ao abrir um projeto com mestres, os espaços são substituídos pelos que vieram no arquivo. Arquivos sem o bloco mantêm os mestres fixados da sessão para permitir montar uma família a partir de arquivos individuais. O histórico de desfazer geral é reiniciado ao abrir um arquivo. Versões manuais continuam disponíveis. Versões antigas do programa podem descartar os campos adicionais ao salvar.

**Regras OpenType (.fea)** aceita até 65.536 caracteres de instruções locais, com nomes de glifos definidos pelo Studio. Por exemplo, `feature calt { sub u00041 by u00042; } calt;` troca A por B quando o leitor ativa calt. `include` é recusado. Para determinar explicitamente os sistemas de escrita, declare languagesystem antes das regras. Com o layout automático ativo, na ausência dessas declarações, o gerador deriva as tags dos caracteres e cria âncoras de marcas sobre bases e marcas. As classes de combinação suportadas são 200, 202, 218, 220, 222, 228, 230, 232, 233 e 234. A mera presença de uma tag não cria desenhos nem todas as regras linguísticas necessárias. Verifique cada idioma com um falante e amostras reais.

**Proteções do auxiliar**. No Linux, com libseccomp.so.2 presente, o filtro de chamadas de sistema recusa criação de sockets, operações de rede específicas, ptrace, acesso à memória de outros processos e mudanças de montagem. No Windows um Job Object limita o grupo a 16 processos, 1.536 MiB por processo e 2.048 MiB no grupo, encerrando os filhos quando o processo termina. Esses controles complementam a validação de entrada. Não constituem uma sandbox completa para arquivos não confiáveis.
