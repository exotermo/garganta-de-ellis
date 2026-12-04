# Gravidade central e altitude

**Categoria:** Modelo esférico newtoniano. **Etapa:** P3. **Módulo Rust proposto:** `physics/gravity`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#02-gravidade-newtoniana) · [Catálogo](../README.md)

## Equações em texto

```text
g(h)=GM/(R+h)^2; a(r)=-GM r/||r||^3
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| G | m³ kg⁻¹ s⁻² | constante gravitacional |
| M | kg | massa da Terra aproximada |
| R; h | m | raio de referência e altitude |
| r | m | vetor do centro até o corpo |
| g; a | m/s² | magnitude e vetor de aceleração |

## Hipóteses e domínio de validade

Terra esférica e não rotativa; R+h>0 e ||r||>0. Desconsidera latitude, rotação e irregularidades.

## Fundamentação e derivação

Lei inversa do quadrado para massa esférica; substituir distância radial por R+h e normalizar r.

## Exemplo de referência

G=6,67430e-11, M=5,9722e24, R=6,371e6 dão g(0)≈9,82030 m/s².

## Verificação prevista

Verificar queda com altitude, direção radial e singularidade recusada. Não forçar igualdade com g_n.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [NIST/CODATA: constantes](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) — N01.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
