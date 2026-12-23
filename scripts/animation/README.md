# Intercâmbio de animações do CD Draw

Os adaptadores são opcionais e executados nos programas de destino. O editor continua nativo em Rust. Os arquivos gerados contêm imagens rasterizadas. Guarde o desenho original para editar vetores, chaves, relações e simulações.

## Exportar pelo CD Draw

1. Abra **Animação → Linha do tempo e propriedades** e defina FPS e o último quadro. O primeiro quadro é 0.
2. Para movimento cíclico, marque **Ida e volta**. Isso ativa **Repetir**. Para os quadros 0 a 3, um ciclo exportado contém 0, 1, 2, 3, 2, 1. Desmarcar Repetir desativa a ida e volta.
3. Em **Animação → Exportar sequência PNG…**, escolha uma pasta de destino. Com 30 FPS o programa cria a subpasta CD-Draw-30fps. Se já existir, selecione outro destino. Os quadros vão de frame_00000.png em diante com canal alfa, enquadramento fixo e 1920 pixels no lado maior. O comando dispensa FFmpeg.
4. Confira a mensagem de conclusão antes de importar. Falhas de gravação podem deixar uma sequência parcial. Uma sequência longa pode ocupar vários GB. Não altere os nomes dos arquivos.

Execute os exemplos na raiz do repositório. Use caminhos absolutos existentes para a pasta de entrada e novos para os arquivos de saída. No Windows substitua os executáveis pelos caminhos completos de blender.exe ou do Godot. Use aspas em caminhos com espaços.

## Blender 4.3

```sh
blender --background --factory-startup --python-exit-code 1 --python scripts/animation/blender_sequence.py -- "/projeto/CD-Draw-30fps" "/projeto/peca.blend"
```

Abra o arquivo no espaço de edição de vídeo. A faixa começa no quadro 1 do Blender e aponta para a sequência externa. Preserve os PNGs ao mover o projeto. O script configura FPS, resolução, duração e transformação de visualização Standard. Use uma sessão de fábrica separada, sem um projeto aberto.

## Godot 4

```sh
godot --headless --script scripts/animation/godot_frames.gd -- "/projeto/CD-Draw-30fps" "/projeto/peca.res"
```

Use o recurso SpriteFrames no campo Sprite Frames de um AnimatedSprite2D. Reproduza a animação default. Ajuste o loop no Godot conforme necessário. Os quadros ficam incorporados. O adaptador limita as imagens decodificadas a 256 MiB para evitar consumo excessivo de memória. Divida tomadas longas. A sequência PNG não registra o estado de repetição.

## Movimento e mecânica

- Selecione uma peça e insira duas chaves com posições diferentes. Em **Editor de curvas**, escolha a primeira chave para ajustar o trecho que começa nela. Em **Potência**, 2 acelera, 0,5 desacelera, −2 faz as duas coisas. **Manter pose** conserva os valores até a próxima chave. Os três quiques afetam a interpolação, independentemente da restituição física.
- Para um pêndulo, escolha uma peça fechada sem chaves, habilite **Dinâmico** na simulação, marque **Articulação em eixo fixo** e desloque o eixo em X, por exemplo −20 mm. A referência é o centro da caixa do objeto e Y cresce para cima. Gere os quadros e reproduza. A articulação liga a peça ao mundo. Para refazer a simulação desfaça a geração de chaves antes de alterar a configuração.
- Nos formatos MP4 e WebM a ida e volta produz um ciclo. A repetição contínua depende do reprodutor. GIF aceita o marcador de repetição. O vídeo usa FFmpeg externo.

## Synfig e OpenToonz

```sh
python3 scripts/animation/sequence_level.py "/projeto/CD-Draw-30fps" "/projeto/nivel"
```

Use uma pasta de saída inexistente. O adaptador copia os PNGs sem recompressão, exigindo espaço para uma segunda sequência. No Synfig importe CDDraw.lst. No OpenToonz carregue o nível de imagens CDDraw.0001.png em diante e configure os FPS da cena de acordo com a pasta original. Uma interrupção pode deixar uma pasta parcial. Confira a contagem antes de usar.

Referências de formato, sem copiar implementação dos editores

- https://github.com/synfig/synfig/blob/master/synfig-core/src/synfig/listimporter.cpp
- https://github.com/opentoonz/opentoonz/blob/master/toonz/sources/common/tsystem/tfilepath.cpp
