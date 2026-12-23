## RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** CONCLUÍDO para os módulos e adaptadores indicados, PARCIAL para integração de todos os editores.
- **Objetivo da Tarefa:** Usar componentes de animação open source no CD Draw, com controles nativos para curvas, reprodução, articulação e saída para outros programas.
- **Escopo Afetado:** alefe7z/Cdrtracedraw, branch codex/animation-rig, base ef04f2660, implementação 0256ec928. Não foi feita integração à main. Não foram localizados pacotes novos do usuário na pasta compartilhada. Foram usados trechos das referências disponíveis e fontes oficiais.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** apps/tracedraw/src/ui/motion/timing.rs. **Ação:** CRIADO. **Mudança:** Timing, Pose::progress e Clip::{sequence,advance} implementam retenção, potência com expoente de −10 a 10, três curvas de quique e reflexão temporal por fase inteira.
- **Alvo:** apps/tracedraw/src/ui/motion.rs. **Ação:** MODIFICADO. **Mudança:** Track::at e graph compartilham a curva. Pose.timing e Clip.ping_pong têm defaults para desenhos antigos. Player.reverse registra o sentido da prévia. ruler, command, menu e export oferecem Ida e volta e menu.anim.png. encode temporiza o GIF pelo índice de saída.
- **Alvo:** apps/tracedraw/src/ui/motion/video.rs. **Ação:** MODIFICADO. **Mudança:** encode percorre Clip::sequence no lugar do intervalo crescente para MP4 e WebM.
- **Alvo:** apps/tracedraw/src/ui/motion/physics.rs. **Ação:** MODIFICADO. **Mudança:** Body.anchor opcional, panel e bake permitem conectar um corpo dinâmico a uma base fixa sem colisor por RevoluteJointBuilder, convertendo mm em m. Eixo relativo ao centro da caixa, Y positivo para cima.
- **Alvo:** apps/tracedraw/src/ui/motion/sequence.rs. **Ação:** CRIADO. **Mudança:** write gera PNGs RGBA com render_page, enquadramento fixo e lado maior de 1920 pixels numa subpasta CD-Draw-<FPS>fps exclusiva.
- **Alvo:** apps/tracedraw/lang/en.toml e apps/tracedraw/lang/pt-BR.toml. **Ação:** MODIFICADO. **Mudança:** 14 novas entradas por idioma.
- **Alvo:** scripts/animation/blender_sequence.py. **Ação:** CRIADO. **Mudança:** cria faixa de imagens externas no editor de vídeo do Blender, com duração, dimensões e FPS da sequência.
- **Alvo:** scripts/animation/godot_frames.gd. **Ação:** CRIADO. **Mudança:** cria recurso SpriteFrames .res com imagens incorporadas até 256 MiB decodificados.
- **Alvo:** scripts/animation/sequence_level.py. **Ação:** CRIADO. **Mudança:** duplica quadros com numeração CDDraw.0001.png e gera CDDraw.lst com FPS.
- **Alvo:** scripts/animation/README.md e THIRD_PARTY_MOTION.md. **Ação:** CRIADO. **Mudança:** instruções, links de origem e licenças MIT.
- **Alvo:** ATTRIBUTION.md, docs/agents/CONTEXT.md, docs/agents/STATUS.md e docs/agents/handoffs/README.md. **Ação:** MODIFICADO. **Mudança:** referências de licença, contexto, histórico automático e índice.
- **Alvo:** docs/agents/handoffs/2026-12-23-motion-interchange.md. **Ação:** CRIADO. **Mudança:** registro de entrega e validação.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** portar Math::ease do Godot 4.4 e as funções de quique do Bevy 0.16.1 em f64. A reflexão temporal segue a semântica de LinearAnimationInstance do Rive com cálculo independente por módulo. Rapier e Parry já integrados permanecem responsáveis pela física. FFmpeg permanece externo. O guia de uso fica em [scripts/animation/README.md](../../../scripts/animation/README.md).
- **Alternativas descartadas:** incorporar editores completos ou misturar implementação GPL do Blender, Synfig e SolveSpace com o núcleo Rust. Os adaptadores opcionais rodam fora do editor. SolveSpace é uma referência CAD, sem integração de solver nesta entrega.
- **Invariantes/Restrições:** guardar o original nativo. PNG transfere a aparência rasterizada, sem rig ou curvas editáveis. Ida e volta ativa Repetir e evita duplicar as duas extremidades. Não substituir saídas existentes. Conservar os avisos de licença nas distribuições.

### 4. Verificação e Evidências
- **Validado:** rustfmt --edition 2021 --check apps/tracedraw/src/ui/motion.rs, git diff --check e verificação das 92 chaves anim.* e menu.anim.* nos dois idiomas. Linux. 16 testes aprovados, 0 falhas, 5305 filtrados.

```sh
cargo --config 'profile.dev.package."*".opt-level=0' test --locked -j2 -p tracedraw --lib -- --test-threads=1 --include-ignored ui::motion the_menu_bar_lists_fifteen_menus_in_order menu_commands_are_listed_and_run_by_key shortcuts_of_the_users_run_menu_commands
```

- Passaram pin_drives_pendulum, curves_and_legacy, reflected_playback_matches_export, sequence_alpha_and_no_overwrite, export_and_probe (H.264 e VP9 via FFprobe), GIF, gravação nativa, engrenagens, trajetória, menus e atalhos. Executado em separado motion_preview_shot com MOTION_SHOTS definido, aprovado. Total de 17 testes distintos.
- Quatro PNGs do teste de página vazia preservados para intercâmbio, 1358 × 1920 a 30 FPS. Blender 4.3.2 reabriu o .blend com os quatro caminhos corretos e duração 4. Godot 4.7.2 reabriu SpriteFrames com 4 quadros e alfa 0 no pixel (0,0). sequence_level.py criou cópias idênticas em bytes e LST ordenado com FPS 30, recusou pasta existente.
- **Alvo:** docs/agents/handoffs/motion-interchange-menu.png e docs/agents/handoffs/motion-interchange-motor.png. **Ação:** CRIADO. **Mudança:** capturas Linux do teste visual, distintas da página vazia usada para verificar o alfa.

![Menu](motion-interchange-menu.png)
![Linha do tempo](motion-interchange-motor.png)

- **Não validado:** Windows, Android, suíte completa, abertura visual em Synfig e OpenToonz, desempenho de sequências longas e renderização final de projetos de produção.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** sequência extensa pode consumir GB e uma falha deixar pasta parcial. Reexportar em outro destino após conferir o erro. Blender mantém links externos. Godot usa memória para incorporar os sprites. Programas anteriores podem ignorar novos campos. A simulação continua convexa e síncrona.
- **Pendências/Bloqueios:** validar nos demais sistemas e editores. O eixo une um corpo ao mundo. Ainda não há articulação física entre dois corpos móveis, IK de personagem ou conversão bidirecional de projetos.
- **Próximo passo recomendado:** no Windows, testar uma alavanca com eixo deslocado, reproduzir ida e volta e comparar os quadros exportados com a prévia. Importar em Synfig e OpenToonz antes de integrar à main.
