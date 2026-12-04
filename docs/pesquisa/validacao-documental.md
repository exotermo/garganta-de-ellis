# Verificação desta entrega documental

Registro da etapa de documentação anterior à implementação. Para o estado atual, veja [resultado da implementação](../resultado-implementacao.md).

Revisão: 2026-10-16. Escopo: README, documentação, equações e coletor de inventário. Não houve implementação do motor Rust, instalação de toolchain ou alteração de drivers.

## Verificações executadas

| Verificação | Resultado |
|---|---|
| Pastas de cálculo | 24, cada uma com README e MathML próprio |
| XML dos arquivos `.mml` | 24 arquivos analisados sem erro de sintaxe |
| Estrutura MathML | Namespace, elementos utilizados, tokens e número de filhos de frações/potências/raízes/sobrescritos verificados |
| Equações | 89 linhas de equações/relações no catálogo |
| XHTML | XML bem formado, 24 seções, MathML incorporado igual ao original de cada pasta |
| Navegação | Links relativos e âncoras do visualizador conferidos por existência |
| Exemplos aritméticos | 29 contas recalculadas independentemente, todas dentro da tolerância da conferência |
| Coletor | Sintaxe `bash -n` válida; modo de inventário executado nesta sessão |
| Formatação | Arquivos Markdown inspecionados para espaços finais |

As contas e resultados estão em [verificacao-numerica.json](verificacao-numerica.json). Entradas e fórmulas podem ser conferidas nas pastas do [catálogo](../matematica/README.md). As tolerâncias dessa conferência aritmética não substituem os critérios do futuro integrador Rust.

O [inventário](ambiente-desenvolvimento.txt) foi gerado com:

```bash
bash docs/ferramentas/coletar-ambiente.sh
```

A verificação estática do coletor foi feita com:

```bash
bash -n docs/ferramentas/coletar-ambiente.sh
```

Para as equações foi usado um parser XML, comparando árvores, namespace, estrutura e tokens, além de recalcular os exemplos com aritmética de dupla precisão. A dedução das geodésicas e a conservação de sua restrição estão explicitadas na [pasta 15](../matematica/15-geodesicas-nulas/README.md).

## Limites

- XML bem formado e estrutura coerente não equivalem a validação completa por esquema W3C nem prova formal de cada equação.
- O XHTML não teve aparência inspecionada em navegador nesta sessão; requer navegador com suporte a MathML para visualização.
- As referências foram pesquisadas em fontes primárias, com rastreabilidade em [fontes](fontes.md). Não foi feita uma auditoria automática de disponibilidade futura de todas as URLs.
- O Atom não foi inspecionado. O relatório é do notebook exposto ao agente; o contexto gráfico não foi criado.
- Não existem testes Cargo executáveis ainda; não há benchmark nem validação experimental do fluido.

Esses limites estão convertidos em tarefas e critérios de aceite no [plano](../plano-de-acao.md).
