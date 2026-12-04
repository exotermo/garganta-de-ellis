# ADR 0004 — Referência física antes da otimização

**Estado:** aceita como base; parâmetros experimentais pendentes.

## Decisão

Começar por corpo pontual, gravidade uniforme, arrasto efetivo e RK4 validado. Reologia é relação constitutiva isolada. Óptica de Ellis possui referência CPU antes de LUT/GPU. Destino, máscara elíptica, estabilizador e duração são regras fictícias.

A escala `b c⁴/G` não será chamada de energia física comprovada de abertura. A pesquisa de [James et al.](https://arxiv.org/html/1502.03809v1) fundamenta a visualização de geometrias hipotéticas, não um mecanismo de fabricação.

## Consequências

O primeiro resultado prevê o modelo escolhido, não o jato real completo. Refinar integrador sem calibração não elimina erro do modelo. Não iniciar CFD, partículas hidrodinâmicas ou solução dinâmica das equações de Einstein antes de definir dados, erro e orçamento. Cada otimização mantém uma comparação contra a referência e publica suas aproximações.

## Implementação desta decisão

O [motor Rust](../motor-rust.md) e o [relatório de execução](../resultado-implementacao.md) registram a materialização e os limites desta decisão. Atom, sensores e display físico permanecem pendentes.
