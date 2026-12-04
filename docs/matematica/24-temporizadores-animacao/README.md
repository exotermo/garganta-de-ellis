# Temporizadores, abertura e colapso

**Categoria:** Regra de estado e animação fictícia. **Etapa:** P2/P5. **Módulo Rust proposto:** `simulation/timers`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#24-temporizadores-animacao) · [Catálogo](../README.md)

## Equações em texto

```text
T_left=max(0,T-(t-t_enter)); q=clamp((t-t_enter)/T,0,1); a_open=3q²-2q³; N_ticks=ceil(T/h)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| t; t_enter; T; T_left | s | tempo simulado, entrada, duração positiva e restante |
| q; a_open | 1 | progresso e escala visual em [0,1] |
| h | s | passo físico |
| N_ticks | inteiro | duração arredondada para ticks |

## Hipóteses e domínio de validade

T>0; durações zero exigem transição instantânea definida separadamente. Smoothstep é escolha visual, não dinâmica da garganta. No colapso, usar 1-a_open.

## Fundamentação e derivação

Contagem regressiva por tempo de entrada; polinômio cúbico tem valor 0/1 e derivada zero nas extremidades. Regra artística explícita.

## Exemplo de referência

Para abertura de 1,5 s, em 0,75 s q=0,5 e escala=0,5. Com h=1/240 s, duração=360 ticks.

## Verificação prevista

Início/fim exatos, limites, pausa e ausência de evento duplicado. Se T/h não for inteiro, erro de quantização menor que um tick.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
