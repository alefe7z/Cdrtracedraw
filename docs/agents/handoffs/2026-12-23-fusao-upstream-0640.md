# RELATÓRIO DE HANDOFF

## 1. Metadados

- **Status:** CONCLUÍDO.
- **Objetivo da tarefa:** trazer as correções novas do TraceDraw original, com OK do dono.
- **Escopo afetado:** `claude/dazzling-gauss-f5ilgt`, base `a4d16637d`. Fusão de `upstream/main` em `404b631eb` (4 commits).

## 2. Alterações Executadas (Diff Lógico)

- **`.cdr`, abrir:** bordas de pincel vão para o objeto da tabela de ligação; versão 18 com cabeçalho `CDRI` abre.
- **`.cdr`, salvar:** marcadores e números de parágrafo; deslocamento de linha de base, ângulo, deslocamento e espaçamento de caracteres (versão 16 em diante).
- **Texto:** Desfazer depois de recortar todo um texto novo (`App::leave_text_for_undo`); espaço em texto da direita para a esquerda.
- **Ferramenta Forma:** cantos arredondados até 1 grau fora da tangente; Editar > Excluir apaga o segmento escolhido.
- **Painel Objetos:** linhas de camada oculta ou bloqueada não selecionam nem abrem menu.
- **Extrair conteúdo:** os objetos extraídos ficam selecionados.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Fusão sem conflitos; nenhum arquivo do CD Draw foi alterado à mão.
- Nenhum código de rede nos 4 commits.

## 4. Verificação e Evidências

- Suíte completa do app: 5450 ok, 0 falhas, 94 ignorados.
- `--lib`: core 844 ok, cdr 509 ok, io 440 ok, text 224 ok.
- `scripts/linux/offline_check.sh`: nenhum socket de rede.

## 5. Riscos, Pendências e Próxima Ação

- Não testado no Windows nem no CorelDRAW.
- O instalador do commit `a4d1663` não contém estas correções.
