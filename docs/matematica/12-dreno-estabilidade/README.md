# Dreno, encerramento e indicador

**Categoria:** Balanço de energia e regra fictícia. **Etapa:** P2. **Módulo Rust proposto:** `domain/portal`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#12-dreno-estabilidade) · [Catálogo](../README.md)

## Equações em texto

```text
E(t)=max(0,E0-P_drain t); t_end=min(T_max,E0/P_drain); S=100 clamp(E/E_ref,0,1)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| E0 | J | energia no início de STABLE, após custos de abertura |
| P_drain | W | dreno constante; sem recarga nesta regra |
| T_max | s | limite de duração, inicialmente 60 s |
| E_ref | J | escala positiva do indicador fictício |
| S | % | indicador de energia; não observável relativístico |
| t | s | tempo desde a entrada em STABLE |

## Hipóteses e domínio de validade

P_drain>0 para a fórmula de t_end; se P_drain=0, t_end=T_max. E0≥0. Colapsar no primeiro evento de tempo ou energia.

## Fundamentação e derivação

Integrar dreno constante e comparar primeiro instante de energia zero com prazo; porcentagem é escolha de UI.

## Exemplo de referência

E0=10 MJ, P_drain=100 kW, T_max=60 s: encerra por tempo e restam 4 MJ. A 200 kW, energia acaba em 50 s.

## Verificação prevista

Não permitir energia negativa. A duração máxima e o indicador energético são independentes: S pode ser positivo ao terminar por tempo.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
