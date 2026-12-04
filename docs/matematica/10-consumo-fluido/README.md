# Dose e autonomia do reservatório

**Categoria:** Contabilidade de volume. **Etapa:** P2. **Módulo Rust proposto:** `domain/fluid`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#10-consumo-fluido) · [Catálogo](../README.md)

## Equações em texto

```text
V_after=V_before-V_dose; N=floor(V_before/V_dose)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| V_before; V_after | m³ | volume antes/depois |
| V_dose | m³ | dose positiva por disparo aceito |
| N | inteiro | disparos completos restantes |

## Hipóteses e domínio de validade

Dose constante; sem recarga ou perdas no modelo inicial. Subtrair só se V_before≥V_dose e transição de disparo foi aceita.

## Fundamentação e derivação

Conservação de volume por transação de disparo; parte inteira dá número de doses completas.

## Exemplo de referência

120 mL / 15 mL = 8 disparos completos. O nono é recusado e o volume permanece zero.

## Verificação prevista

Rejeitar dose zero/negativa. Não usar clamp para esconder dose insuficiente ou consumo duplicado; considerar arredondamento na conversão de unidades.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
