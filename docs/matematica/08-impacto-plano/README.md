# Impacto no plano entre amostras

**Categoria:** Geometria e aproximação de evento. **Etapa:** P3. **Módulo Rust proposto:** `physics/collision`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#08-impacto-plano) · [Catálogo](../README.md)

## Equações em texto

```text
d_i=n·(x_i-p_wall); α=d0/(d0-d1); x_hit=x0+α(x1-x0); t_hit=t0+αh
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| n | 1 | normal unitária do plano |
| p_wall; x_i | m | ponto do plano e amostras do projétil |
| d_i | m | distância assinada |
| α | 1 | fração do segmento em [0,1] |
| h; t_hit | s | intervalo e instante estimado |

## Hipóteses e domínio de validade

Aplicar apenas com cruzamento válido e denominador não nulo. Segmento aproxima trecho de trajetória curva. Plano infinito não comprova área livre para a elipse.

## Fundamentação e derivação

Resolver n·(x0+α(x1−x0)−p_wall)=0 para α; o erro da curva exige teste separado.

## Exemplo de referência

Plano x=2 m, segmento de x=1 a x=3 em 0,1 s: α=0,5 e impacto em t0+0,05 s.

## Verificação prevista

Conferir distância residual ao plano e refinar por subpassos. Tratar origem no plano, tangência, segmento paralelo e limites de parede finita.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
