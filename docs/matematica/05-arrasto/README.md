# Arrasto e aceleração resultante

**Categoria:** Modelo aerodinâmico efetivo. **Etapa:** P3. **Módulo Rust proposto:** `physics/ballistics`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#05-arrasto) · [Catálogo](../README.md)

## Equações em texto

```text
u=v-w; F_d=-ρ_air C_d A ||u||u/2; a=a_g+F_d/m
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| v; w; u | m/s | velocidade do corpo, do ar e relativa |
| ρ_air | kg/m³ | densidade do ar |
| C_d | 1 | coeficiente efetivo na área escolhida |
| A | m² | área frontal de referência |
| m; F_d; a | kg; N; m/s² | massa, força e aceleração |

## Hipóteses e domínio de validade

Corpo de massa/área efetivas constantes; C_d escolhido para o regime. Não resolve forma líquida nem dependência completa com Reynolds.

## Fundamentação e derivação

Converter força escalar de arrasto em vetor multiplicando pela direção oposta; a forma ||u||u evita divisão por zero.

## Exemplo de referência

Com ρ_air=1,225, C_d=0,47, A≈7,35335e-4 m² e |u|=40 m/s: |F_d|≈0,338695 N.

## Verificação prevista

Quando u=0, força exatamente zero sem normalização singular. F_d·u≤0; vento igual à velocidade do corpo elimina arrasto.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [NASA: arrasto](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/) — N03.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
