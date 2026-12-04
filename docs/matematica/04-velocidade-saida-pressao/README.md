# Velocidade e vazão ideais de saída

**Categoria:** Bernoulli ideal; estimativa a calibrar. **Etapa:** P3. **Módulo Rust proposto:** `physics/fluid`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#04-velocidade-saida-pressao) · [Catálogo](../README.md)

## Equações em texto

```text
v_ideal=sqrt(2Δp/ρ); Δp_ideal=ρv²/2; Q=C_q A_bico v_ideal; t_dose=V_dose/Q
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| Δp | Pa | pressão diferencial, não absoluta |
| ρ | kg/m³ | densidade do líquido |
| v_ideal | m/s | velocidade ideal |
| C_q | 1 | coeficiente efetivo de vazão |
| A_bico | m² | área do bico |
| Q; V_dose; t_dose | m³/s; m³; s | vazão, dose e duração |

## Hipóteses e domínio de validade

Reservatório ideal de grande seção, mesma altitude, líquido incompressível e pressão constante. C_q precisa de medição; o modelo não resolve o gás/valvula ou reologia no bico.

## Fundamentação e derivação

Igualar queda de pressão ao ganho de energia cinética por volume; vazão é área×velocidade com coeficiente declarado.

## Exemplo de referência

ρ=1200 kg/m³ e v=40 m/s implicam Δp_ideal=960000 Pa. Não é medição do aparelho.

## Verificação prevista

Recusar Δp<0 no modelo de descarga selecionado e divisão por vazão zero. Comparar velocidade/volume com ensaios antes de uso preditivo.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [NASA: Bernoulli](https://www.grc.nasa.gov/www/k-12/airplane/bern.html) — N04.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
