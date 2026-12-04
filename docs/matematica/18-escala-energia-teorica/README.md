# Escala dimensional de energia

**Categoria:** Análise dimensional; não custo físico de portal. **Etapa:** P5. **Módulo Rust proposto:** `physics/energy-scale`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#18-escala-energia-teorica) · [Catálogo](../README.md)

## Equações em texto

```text
E*=b c^4/G; M*=E*/c²
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| b | m | escala de comprimento positiva, raio da garganta |
| c | m/s | velocidade da luz no vácuo |
| G | m³ kg⁻¹ s⁻² | constante gravitacional |
| E* | J | escala dimensional positiva |
| M* | kg | massa equivalente da escala, não massa real do aparelho |

## Hipóteses e domínio de validade

Não calcula tensor de energia-momento, sinal de densidade exótica, energia total ou dinâmica de formação. Coeficiente escolhido igual a 1 apenas para escala.

## Fundamentação e derivação

Combinação de b,c,G com dimensão de energia. A equação é identificada como escala, sem atribuição de um custo universal a Morris–Thorne.

## Exemplo de referência

Para b=1 m, E*≈1,210256e44 J e M*≈1,346591e27 kg.

## Verificação prevista

Unidades: (m)(m⁴/s⁴)/(m³/(kg s²))=kg m²/s². Linear em b; não converter o resultado em viabilidade física.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [NIST/CODATA: constantes](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) — N01.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
