# Carga e tempo até o limiar

**Categoria:** Balanço físico aplicado a fonte fictícia. **Etapa:** P2. **Módulo Rust proposto:** `domain/energy`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#11-carga-capacitor) · [Catálogo](../README.md)

## Equações em texto

```text
dE/dt=ηP-P_aux; E_next=clamp(E+(ηP-P_aux)h,0,E_max); t_charge=(E_goal-E0)/(ηP-P_aux)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| E; E0; E_goal; E_max | J | energia atual/inicial, alvo e capacidade |
| P; P_aux | W | potência fornecida e consumo auxiliar |
| η | 1 | eficiência em [0,1] |
| h; t_charge | s | passo e duração ideal |

## Hipóteses e domínio de validade

Potências/eficiência constantes durante o trecho. Fórmula de tempo exige potência líquida positiva e E0≤E_goal≤E_max; se já carregado, tempo zero.

## Fundamentação e derivação

Integrar potência líquida dE/dt e resolver o instante de atingir o limiar; fonte de 5 MW é ficção do aparelho.

## Exemplo de referência

η=1, P_aux=0, P=5 MW: em 2 s entram 10 MJ; de zero a 300 MJ são 60 s.

## Verificação prevista

Verificar saturação, carga inicial e potência líquida nula/negativa. Registrar energia descartada ao saturar se necessário fechar o balanço.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
