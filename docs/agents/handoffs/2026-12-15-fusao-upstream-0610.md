# RELATÓRIO DE HANDOFF — Fusão do TraceDraw v0.61.0 + 12 commits no CD Draw

## 1. Metadados

- **Status:** CONCLUÍDO
- **Objetivo:** trazer a v0.61.0 do TraceDraw original e os 12 commits seguintes (`upstream/main` 4e97ef622) para o CD Draw, mantendo tudo o que o CD Draw já tem.
- **Escopo:** fusão `upstream/main` → `claude/dazzling-gauss-f5ilgt`; 99 commits do original (base comum: v0.60.2, eecd122c8).
- **Branch:** `claude/dazzling-gauss-f5ilgt`
- **Antes:** 4d4ab6a45

## 2. Alterações Executadas (Diff Lógico)

- **Fusão:** 259 arquivos do original, com 31 em conflito.
- **`apps/tracedraw/lang/*.toml`** (23 arquivos): os textos do CD Draw foram mantidos e os textos novos do original foram acrescentados, de 26 a 29 por idioma.
- **`apps/tracedraw/lang/hu.toml`** — NOVO (húngaro): os textos do CD Draw ficam em inglês até serem traduzidos (904 chaves). "TraceDraw" virou "CD Draw".
- **`ui/options.rs` e `ui/options_global.rs`:** as telas de Opções do CD Draw foram mantidas. O "Modo avançado" do original não entrou: o CD Draw mostra todas as opções sempre.
- **As 10 opções novas** estão nas telas do CD Draw, todas desligadas por padrão:
  - Geral: documentos recentes em miniaturas grandes.
  - Exibição: aramado simples; botão do meio move o desenho na tela cheia.
  - Edição: contornos de retângulo e elipse continuam retângulo e elipse; efeitos abrem com os últimos valores; setas no painel Objetos; setas de linha e coluna em qualquer tabela.
  - Texto: quadro feito de uma forma mostra a forma.
  - Curvas: Curva de 3 pontos com três cliques; medidas digitadas enquanto desenha.
- **`ui/menus.rs`:**
  - O submenu Janela > Área de trabalho do CD Draw ganhou a opção "Essencial".
  - O resto do submenu e o teste do navegador do original ficaram de fora, como antes.
- **`ui/thanks.rs`** — REMOVIDO. Era o cartão "obrigado" com links para o GitHub, o que exige rede. Saiu de Boas-vindas e de Sobre.
- **`export.rs`:** a separação de cores usa o `ink_coverage` do CD Draw, junto com a correção do original para modos de mescla.
- **`eyedropper.rs`:** entrou a versão do original da correção do conta-gotas de atributos em imagens (#6434), que faz o mesmo que a nossa e acrescenta `from_picture`.
- **`symmetry_edit.rs`:** as linhas de simetria que estão sendo arrastadas não atraem a si mesmas. Com a atração mais forte das guias, que é nova no original, o arraste delas ficava preso.
- **Testes ajustados:**
  - `propbar.rs`: o teste de larguras de contorno separa as duas aparições de "0.2 mm" da caixa do CD Draw.
  - `guides.rs` e `raster.rs`: dois testes do original foram adaptados à API do CD Draw.
  - `pick_drag_tests.rs`: saiu o teste das abas de Opções do original, que é outra tela.
  - `shortcuts.rs`: ficaram de fora os testes de atalhos do Mac e do navegador, que o CD Draw já não tinha.
- **`crates/render/src/lib.rs`:** os dois módulos de teste foram mantidos.

## 3. Decisões Técnicas e Invariantes (Não Quebrar)

- Tudo continua offline: o único código novo com rede era o cartão de agradecimento, e ele saiu.
- Ficaram mantidos o visual, as telas de Opções, os menus, o Hub de cores, as unidades ampliadas e as guias do CD Draw.
- O egui passou a vir de `vendor/egui`, um patch do original para botões que só mostram a moldura sob o ponteiro (#6328).
- Versão do workspace: 0.61.0.

## 4. Verificação e Evidências

- `cargo build -p tracedraw`: sem erros. Os avisos de código não usado já existiam.
- `cargo test -p tracedraw-core --lib`: 820 ok.
- `cargo test -p tracedraw-render --lib`: 256 ok.
- `cargo test -p tracedraw --lib` (bateria completa): 5150 ok e 2 falhas. As duas foram corrigidas acima; em seguida, os 26 testes de simetria e o teste das larguras de contorno passaram.
- Bateria completa repetida depois das correções (255e6ef57): 5152 ok, 0 falhas, 85 ignorados.
- **Não validado:** o app não foi testado no Windows nem verificado na tela (Xvfb).

## 5. Riscos, Pendências e Próxima Ação

- O húngaro mostra os textos do CD Draw em inglês até serem traduzidos.
- Ajustes do original que dependem do Modo avançado (opções escondidas) ficam sempre visíveis no CD Draw, nas telas que já as mostravam.
- **Próxima ação:** o dono testar as opções novas; gerar instalador só sob ordem.
