# RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** Manter coerência entre prévia, preenchimento e renderização do CD Draw.
- **Escopo Afetado:** Base a1860cac7, branch local codex/color-precision, commit dd1b838f7. Somente relatório compartilhado.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** apps/tracedraw/src/ui/color_docker.rs. **Ação:** MODIFICADO. **Mudança:** square_colors, hue_strip e viewer_look usam from_viewer e to_rgb8 para os sete modelos em vez de HSB genérico fora do CMYK. cached_square_colors inclui modelo, ICC e ganho de ponto. follow_selection segue os valores em modo ao vivo e reconhece os sete modelos. color expõe Aplicar ao escolher. proof_notice permite desligar a prova ativa. Adicionado viewer_matches_stored_fill_in_all_models.
- **Alvo:** apps/tracedraw/src/ui/color_panel.rs, hue_strip. **Ação:** MODIFICADO. **Mudança:** faixa horizontal passa a usar viewer_look.
- **Alvo:** apps/tracedraw/src/ui/color_hub.rs, wheel e color_hub. **Ação:** MODIFICADO. **Mudança:** textura RGB antes sempre em brilho máximo agora modulada por value. Aviso de prova ativa.
- **Alvo:** apps/tracedraw/src/ui/properties_docker.rs, fill_section. **Ação:** MODIFICADO. **Mudança:** inclui proof_notice.
- **Alvo:** docs/agents/handoffs/2026-12-17-precisao-cores.md. **Ação:** CRIADO. **Mudança:** relatório indexado em docs/agents/handoffs/README.md e docs/agents/CONTEXT.md. docs/agents/STATUS.md atualizado pelo hook.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** usar a conversão do preenchimento para os vértices da prévia mantém o modelo original.
- **Alternativas descartadas:** sincronizar sempre apagava a amostra manual após desfazer. Desligar prova automaticamente alteraria a simulação de impressão escolhida.
- **Invariantes/Restrições:** preservar os canais CMYK e o histórico de arraste. Prova altera a visualização. O modo manual permite preparar cores sem aplicar.

### 4. Verificação e Evidências
- **Validado:** git diff --cached --check. `cargo --config 'profile.dev.package."*".opt-level=0' test -j2 -p tracedraw --lib -- --test-threads=1 color_docker color_hub color_panel color_picker proofed_pixels properties_docker` deu 55 aprovações, 0 falhas e 1 ignorado previamente (every_outline_option_is_in_the_properties_docker). Corrigida regressão de desfazer em the_color_panel_lock_applies_the_color_to_fill_and_outline_at_once. RGB, CMYK, HSB, HSL, Lab, Grayscale e YIQ testados com H=209 e três pares S/B por modelo. Pixel central de render_page em retângulo opaco conferido com to_rgb8 e vértices. #F5FF00 renderizado [245,255,0].
- **Não validado:** arquivo Visual 2 do vídeo errro-cores.mp4, prova ativa ou não aos 14 s, perfil ICC do usuário e monitor. O teste compara o render sem prova, não mede o monitor.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** controles ocupam espaço vertical. Interpolação da malha e textura pode diferir dos valores exatos.
- **Pendências/Bloqueios:** confirmar a divergência do vídeo no documento original. Código local.
- **Próximo passo recomendado:** no Visual 2 verificar Exibir > Cores de prova, aplicar #F5FF00 com Aplicar ao escolher ativo, conferir o preenchimento e comparar o centro opaco com prova desligada e ligada.
