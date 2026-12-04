# ADR 0002 — Núcleo modular com portas e adaptadores

**Estado:** aceita para o primeiro marco, 2026-10-16.

## Contexto e decisão

Física e regras precisam funcionar em testes, CLI, janela e prop. Adotar monólito modular com tipos de domínio e contratos no núcleo; tecnologias externas ficam nos adaptadores. A inspiração é [Cockburn](https://alistair.cockburn.us/hexagonal-architecture/).

Começar com dois pacotes Cargo e módulos internos; criar pacotes gráficos quando houver implementação. Snapshots e eventos transportam dados sem dependência do núcleo em GPU ou SO. Primeira versão em uma thread.

## Consequências e alternativas

Uma aplicação monolítica sem fronteiras seria mais rápida de experimentar, mas dificultaria validação independente. Engine/ECS completo e serviços separados acrescentariam conceitos sem demanda atual. O custo da modularidade será mantido baixo: structs/enums e funções antes de traits abstratas. Fronteiras serão revistas quando houver segunda implementação real de adaptador.

## Implementação desta decisão

O [motor Rust](../motor-rust.md) e o [relatório de execução](../resultado-implementacao.md) registram a materialização e os limites desta decisão. Atom, sensores e display físico permanecem pendentes.
