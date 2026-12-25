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

Para experimentar, abra [Matriz.cdfont](Matriz.cdfont) em **Abrir projeto**. São 26 letras maiúsculas e 10 números em módulos quadrados. Clique em **Testar no Hub** e digite `CD DRAW 2026`. Para modificar o A, volte a Criar fonte, escolha A, copie para a página, edite e associe novamente.
