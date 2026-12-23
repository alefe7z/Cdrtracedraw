## RELATÓRIO DE HANDOFF
### 1. Metadados
- **Status:** CONCLUÍDO para integração de física e vídeo no código.
- **Objetivo da Tarefa:** Gerar animações por colisões 2D e exportar vídeo.
- **Escopo Afetado:** tracedraw desktop, branch codex/animation-rig, base bbabe3962, código eea34d865.
### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** apps/tracedraw/Cargo.toml e Cargo.lock. **Ação:** MODIFICADO. **Mudança:** sem Rapier → rapier2d-f64 0.22.0 com parry2d-f64 0.17.6 transitivo.
- **Alvo:** apps/tracedraw/src/ui/motion/physics.rs. **Ação:** CRIADO. **Mudança:** World, Body, panel e bake geram chaves de posição e rotação desde o quadro zero com gravidade, massa, atrito, restituição, velocidades em mm/s e RPM.
- **Alvo:** apps/tracedraw/src/ui/motion/video.rs. **Ação:** CRIADO. **Mudança:** encode envia RGBA ao processo FFmpeg sem shell, gera MP4 fragmentado H.264 ou WebM VP9 sem áudio, fundo branco, lado maior 1080 px com ajuste para dimensões pares.
- **Alvo:** apps/tracedraw/src/ui/motion.rs. **Ação:** MODIFICADO. **Mudança:** Clip.world com serde(default), menu, command, inspector e export passam de GIF e 18 comandos para GIF, MP4, WebM e 21 comandos no desktop.
- **Alvo:** apps/tracedraw/lang/en.toml e apps/tracedraw/lang/pt-BR.toml. **Ação:** MODIFICADO. **Mudança:** 22 novas entradas por idioma incluindo menu.anim.physics, menu.anim.mp4 e menu.anim.webm e mensagem de conclusão generalizada.
- **Alvo:** docs/agents/handoffs/2026-12-23-fisica-video.md. **Ação:** CRIADO. **Mudança:** registro de configuração e testes.
- **Alvo:** docs/agents/handoffs/README.md e docs/agents/STATUS.md. **Ação:** MODIFICADO. **Mudança:** índice e registro automático de commits.
### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** Rapier e Parry (Apache-2.0) alimentam a linha do tempo existente. FFmpeg externo permite usar os codecs instalados.
- **Alternativas descartadas:** incorporar editores completos duplicaria o motor e exigiria conciliar formatos e licenças.
- **Invariantes/Restrições:** preservar chaves existentes, bloquear pivôs personalizados e restrições incompatíveis, manter leitura de arquivos antigos e impedir sobrescrita de vídeos. Até 64 formas fechadas preenchidas visíveis editáveis de nível superior, 20000 pontos por forma, 1 a 60 FPS, quadro final até 3600.
### 4. Verificação e Evidências
- **Validado:** Linux. cargo fetch --target x86_64-unknown-linux-gnu. SHA256 dos dois pacotes conferidos com Cargo.lock. Fonte https://ffmpeg.org/releases/ffmpeg-7.1.5.tar.xz baixada, fftools/ffmpeg.c listado, SHA256 local de668509caf9e35e3cd162473441fdb29538c6d96ed080292b3cf9e6fc5d558f. Usado /usr/bin/ffmpeg 7.1.5-0+deb13u1 pré-instalado.
- cargo --config 'profile.dev.package."*".opt-level=0' test --locked -j2 -p tracedraw --lib -- --test-threads=1 --include-ignored ui::motion the_menu_bar_lists_fifteen_menus_in_order → 10 passaram. gravity_floor_and_existing_keys cobriu queda sobre base e proteção das chaves. export_and_probe confirmou com FFprobe 3 quadros a 24 FPS em ambos os formatos com página vazia.
- Binário de testes com --include-ignored --test-threads=1 motion_preview_shot menu_commands_are_listed_and_run_by_key shortcuts_of_the_users_run_menu_commands → 3 passaram. rustfmt --edition 2021 --check apps/tracedraw/src/ui/motion.rs e git diff --check passaram.
- **Não validado:** Windows, suíte completa, cenas complexas, assinatura do arquivo FFmpeg e compilação desse arquivo.
### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** envoltória convexa ignora furos e reentrâncias. Simulação síncrona pode travar temporariamente a interface.
- **Pendências/Bloqueios:** sem instalador Windows ou FFmpeg embarcado.
- **Próximo passo recomendado:** validar no Windows uma cena animada real nos dois formatos e medir tempo com 64 corpos.

#### Uso
Em Animação → Simulação de corpos rígidos, selecione a base e marque Fixo. Selecione a peça, marque Dinâmico e use Gerar quadros da simulação. Desfaça antes de recalcular.
No Windows instale FFmpeg com libx264 e libvpx-vp9. Inclua a pasta bin no PATH ou defina CD_DRAW_FFMPEG para o caminho absoluto confiável, por exemplo C:\ffmpeg\bin\ffmpeg.exe. Reinicie o CD Draw. Use Animação → Exportar vídeo MP4… ou Exportar vídeo WebM… e escolha um arquivo novo.
