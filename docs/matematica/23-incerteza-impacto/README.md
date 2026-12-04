# Incerteza de saída e sensibilidade

**Categoria:** Aproximação linear e cálculo numérico. **Etapa:** P3/P8. **Módulo Rust proposto:** `physics/uncertainty`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#23-incerteza-impacto) · [Catálogo](../README.md)

## Equações em texto

```text
Σ_out≈J Σ_in J^T; J_ij≈[f_i(z+ε_j e_j)-f_i(z-ε_j e_j)]/(2ε_j); e=||x_pred-x_ref||
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| z | unidades por componente | entradas: pose, velocidade, vento e parâmetros |
| Σ_in; Σ_out | produtos de unidades | covariâncias de entrada/saída |
| J_ij | unidade saída_i/entrada_j | sensibilidade local |
| ε_j | unidade de z_j | perturbação positiva por componente |
| e_j | base de componentes | direção da perturbação |
| e | m | erro de impacto contra referência |

## Hipóteses e domínio de validade

Aproximação de primeira ordem para função diferenciável e incertezas pequenas. Não cobre bem tangência, ausência de impacto ou classes multimodais. Separar erro numérico e erro do modelo.

## Fundamentação e derivação

Linearizar f perto das entradas e propagar covariância. Diferença central aproxima Jacobiano; a fórmula de queda permite uma checagem independente.

## Exemplo de referência

Queda horizontal em x conhecido: y=-g x²/(2v²). Em g=9,80665, x=4 m e v=40 m/s, sensibilidade dy/dv=g x²/v³≈0,00245166 s.

## Verificação prevista

Comparar diferenças finitas com solução analítica simples; variar ε. Não publicar intervalo de confiança sem justificar distribuições e correlações.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [NIST: incerteza](https://www.nist.gov/pml/nist-technical-note-1297/nist-tn-1297-appendix-law-propagation-uncertainty) — N09.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
