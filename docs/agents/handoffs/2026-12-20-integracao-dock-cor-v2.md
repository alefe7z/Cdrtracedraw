# RELATÓRIO DE HANDOFF — Integração do painel Cor v2 do Codex (20/12)

## 1. Metadados
- Data: 2026-12-20
- Agente: Claude
- Branch: `claude/dazzling-gauss-f5ilgt`
- Pedido do dono: "Trazer painel Cor".
- Origem: `codex/color-dock-v2`, commit c7c3195f4. Relatório do Codex: `2026-12-20-dock-cor-v2.md`.

## 2. Alterações Executadas (Diff Lógico)
- Mesclei `codex/color-dock-v2` sem conflito: painel Cor com alvo Preenchimento/Contorno, Anterior/Atual, cores recentes e favoritas, harmonias, opacidade e tintas spot recolhíveis.
- `apps/tracedraw/lang/*.toml`: `docker.current_mix` acrescentado nas 22 línguas que não tinham a chave (marcadas com `# mt`).
- `apps/tracedraw/src/ui/color_docker.rs`: dicas (tooltips) nos controles novos que estavam sem:
  - campos numéricos das barras de canal e da opacidade;
  - botão "+" das favoritas;
  - as 8 casas de cores recentes, inclusive as vazias;
  - cabeçalho "Tintas spot".
  Com dica, esses controles também viram comandos (`ctl.`).

## 3. Decisões Técnicas e Invariantes
- Nenhuma mudança no visual do Codex: só dicas e traduções.
- Nenhum código de rede.

## 4. Verificação e Evidências
- Suíte completa depois do merge: 5206 ok e 1 falha (`every_bar_docker_dialog_and_options_control_has_a_tip`, com 14 controles do painel Cor sem dica).
- Depois da correção, `tip_audit`, color_docker, color_panel, color_picker, color_hub e object_opacity deram 56 ok e 0 falhas.

## 5. Riscos, Pendências e Próxima Ação
- Não testei no Windows nem com escalas de tela diferentes (pendência do Codex).
- O .exe só vai ser gerado quando o dono pedir.
