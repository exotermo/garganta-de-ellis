# Viscosidade aparente por lei de potência

**Categoria:** Modelo constitutivo empírico. **Etapa:** P3. **Módulo Rust proposto:** `physics/fluid`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#09-reologia-lei-potencia) · [Catálogo](../README.md)

## Equações em texto

```text
μ_app=K |γ_dot|^(n-1); τ=K |γ_dot|^(n-1) γ_dot; γ_eff=max(|γ_dot|,γ_min)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| K | Pa·sⁿ | consistência na forma dimensional |
| n | 1 | índice de fluxo |
| γ_dot; γ_min; γ_eff | s⁻¹ | cisalhamento e regularização opcional |
| μ_app | Pa·s | viscosidade aparente |
| τ | Pa | tensão de cisalhamento escalar |

## Hipóteses e domínio de validade

Lei em faixa de cisalhamento/temperatura a calibrar. Para n>1 há espessamento; não implica solidificação. Se regularizar, usar γ_eff no lugar de |γ_dot| e declarar o limite.

## Fundamentação e derivação

Tensão escalar dividida pela taxa de cisalhamento define a viscosidade aparente. O parâmetro K difere de uma viscosidade definida em taxa de referência.

## Exemplo de referência

K=0,8 Pa·s^1,6, n=1,6, |γ_dot|=100 s^-1: μ_app≈12,6791 Pa·s.

## Verificação prevista

n=1 recupera viscosidade constante K; conferir unidades. γ_min deve ser positivo se necessário evitar singularidade para n<1.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [COMSOL: reologia](https://doc.comsol.com/6.4/doc/com.comsol.help.cfd/cfd_ug_fluidflow_single.06.085.html) — N05.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
