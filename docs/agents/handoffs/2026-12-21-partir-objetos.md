# RELATÓRIO DE HANDOFF

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** Simular a dock Partir objetos para o CD Draw.
- **Escopo Afetado:** Conceito visual. Nenhuma alteração no executável.

![Partir objetos](2026-12-21-partir-objetos.png)

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** docs/agents/handoffs/2026-12-21-partir-objetos.png. **Ação:** CRIADO. **Mudança:** proposta visual com corte diagonal de 45°, posição 50% e afastamento de 0,00 mm.
- **Alvo:** docs/agents/handoffs/2026-12-21-partir-objetos.md. **Ação:** CRIADO. **Mudança:** proposta indexada em docs/agents/handoffs/README.md e docs/agents/CONTEXT.md.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** separar posição da linha e escolha da parte mantida. Ao meio passa pelo centro da caixa da peça. Por medida usa a borda indicada como origem, por exemplo 20 mm da direita. Livre permite arrastar duas alças.
- **Alternativas descartadas:** N/A.
- **Invariantes/Restrições:** A e B são cores temporárias da prévia. Manter ambas, Só A ou Só B. Preservar furos e estilos no resultado vetorial.

### 4. Verificação e Evidências
- **Validado:** inspeção visual da simulação.
- **Não validado:** algoritmo de corte e interação com o documento.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** o centro da caixa pode produzir áreas diferentes em formas assimétricas.
- **Pendências/Bloqueios:** implementação funcional pendente.
- **Próximo passo recomendado:** testar corte vetorial de uma placa com furo central e de uma peça assimétrica, incluindo desfazer.

## RELATÓRIO DE HANDOFF — conceito V2

### 1. Metadados
- **Status:** PARCIAL
- **Objetivo da Tarefa:** Estender a proposta de Partir objetos para divisões múltiplas e precisas.
- **Escopo Afetado:** Conceito visual V2 na conversa. A imagem acima corresponde à V1.

### 2. Alterações Executadas (Diff Lógico)
- **Alvo:** docs/agents/handoffs/2026-12-21-partir-objetos.md. **Ação:** MODIFICADO. **Mudança:** corte único → proposta de modos Ao meio, Múltiplo, Livre e Por curva. O modo múltiplo contempla cortes paralelos, grade, radial e diagonal. Prévia com alças, seleção de partes, inversão, afastamento e compensação. Exemplo de 240 mm com cortes a 60, 120 e 180 mm da esquerda.

### 3. Decisões Técnicas e Invariantes (Não Quebrar)
- **Por que esta abordagem:** largura igual facilita fabricação modular. Área líquida igual exige descontar furos e chanfros e recalcular cada posição. Controles avançados devem aparecer conforme o modo.
- **Alternativas descartadas:** tratar largura igual como área igual. Usar afastamento visual como compensação da ferramenta.
- **Invariantes/Restrições:** propor bloqueio individual de linhas, corte por vetor existente, reutilização de configurações e prévia reversível. Ao proteger furos, sinalizar conflitos com a folga solicitada e nunca deslocar uma cota travada sem confirmação. Mostrar divergências de largura, área e perda de material. Preservar as direções da V1.

### 4. Verificação e Evidências
- **Validado:** inspeção da imagem V2 na conversa e divisão aritmética 240/4 = 60 mm com compensação zero.
- **Não validado:** motor de corte e tolerâncias. Régua ilustrativa com 180 repetido.

### 5. Riscos, Pendências e Próxima Ação
- **Efeitos colaterais potenciais:** restrições de folga, área e cotas podem ser incompatíveis.
- **Pendências/Bloqueios:** implementação funcional pendente.
- **Próximo passo recomendado:** testar larguras e áreas em placa chanfrada com furos. Verificar soma das áreas, ausência de sobreposição e desfazer em um passo.
