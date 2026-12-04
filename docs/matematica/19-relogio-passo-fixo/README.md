# Acumulador, ticks e interpolação

**Categoria:** Controle numérico de tempo. **Etapa:** P2. **Módulo Rust proposto:** `simulation/clock`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#19-relogio-passo-fixo) · [Catálogo](../README.md)

## Equações em texto

```text
A_pending=A+Δt_wall; N=floor(A_pending/h); M=min(N,M_max); A_next=A_pending-Mh; t_sim=k h; α=clamp(A_next/h,0,1)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| A; A_pending; A_next | s | acumulador antes/total/restante |
| Δt_wall | s | tempo monotônico recebido |
| h | s | passo fixo positivo |
| N; M; M_max | ticks | pendentes, processados e limite por iteração |
| k | inteiro | total de ticks concluídos |
| α | 1 | peso visual limitado, sem extrapolação |

## Hipóteses e domínio de validade

Não mudar h para acompanhar FPS. Se houver backlog ≥h, registrar atraso e manter dados pendentes. Interpolação normal só ocorre quando o atraso foi consumido; em sobrecarga, congelar no snapshot mais recente.

## Fundamentação e derivação

Decompor tempo acumulado em passos inteiros e resto; M limitado é política explícita do projeto, com backlog preservado.

## Exemplo de referência

h=1/240 s: 60 s correspondem a 14400 ticks. Uma apresentação a 30 FPS normalmente recebe 8 ticks por intervalo.

## Verificação prevista

Comparar replay com taxas de desenho diferentes. Não perder ticks ao limitar M; não extrapolar física quando α atinge 1.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [Fiedler: passo fixo](https://gafferongames.com/post/fix_your_timestep/) — A02.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
