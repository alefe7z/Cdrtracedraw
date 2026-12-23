# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status:** CONCLUÍDO.
- **Objetivo da tarefa:** conferir tudo o que chegou ao repositório, integrar e gerar o `.exe` (ordem do dono).
- **Escopo afetado:** `claude/dazzling-gauss-f5ilgt`, base `ae24cf4c7`. Integrados `origin/main` (`d8dbdaeac`, PR #3, do Muse) e `origin/codex/vectorcraft-extension` (`e16523f16`).

## 2. Alterações Executadas (Diff Lógico)

- **Salvar como (Muse):** todos os formatos de exportação como tipo. Junto com as etapas do Inkscape, são 28 formatos além de `.tdraw` e `.cdr`; o teste do diálogo do sistema recebeu os oito novos.
- **Studio e Módulos (Codex):** retícula vetorial, repetição vetorial (15), inspetor de curva e construção mecânica (7).
- **Comandos:** as chaves dos 22 itens de repetição e construção passaram de `repeat.*`/`mech.*` para `menu.repeat.*`/`menu.mech.*`; sem o prefixo `menu.` eles não aceitavam atalho. Teste novo: `studio_items_are_commands`.
- **Idiomas:** 105 chaves nos outros 22 idiomas (`# mt`, texto em inglês).
- **`ui/btn_icons.rs`:** as quatro janelas entram em `CD_DRAW_REFERENCE_SCREENS` (botões só com texto).
- **Docs:** `docs/behavior/studio.md`, linha em `docs/features.md`.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Exportar por Salvar como não marca o desenho como salvo: a pergunta ao fechar continua valendo e o desenho fica aberto.
- Item de menu novo precisa de chave `menu.*` para virar comando.
- A falha `Negative desired size: [NaN 18.0]` do relatório do VectorCraft foi corrigida em `ae24cf4c7` (`motion::preview` informa `canvas_rect`).

## 4. Verificação e Evidências

- Suíte completa do app: 5447 ok, 0 falhas, 94 ignorados.
- `crates/`, `vendor/` e `Cargo.lock` sem mudança desde `ae24cf4c7`.
- `scripts/linux/offline_check.sh`: nenhum socket de rede.
- Tela (Xvfb): Salvar como aberto no programa; capturas das quatro janelas do Studio.

## 5. Riscos, Pendências e Próxima Ação

- Não testado no Windows à mão.
- `fix/blend-docker-layout` (10/12) fora: muda a aparência do painel Mesclagem (regra 3) e conflita com o código atual.
- TraceDraw original: 4 commits novos depois da última fusão (`435b21f89`, `4635ae92e`, `19f05213e`, `404b631eb`), só correções. Não fundidos; esperam o OK do dono.
- Retícula: uma tinta por vez, sem separação de canais por ICC.
