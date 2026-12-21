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
