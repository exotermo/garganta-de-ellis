# Métrica estática de Ellis

**Categoria:** Geometria relativística hipotética. **Etapa:** P6. **Módulo Rust proposto:** `physics/spacetime`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#14-metrica-ellis) · [Catálogo](../README.md)

## Equações em texto

```text
ds²=-c²dt²+dℓ²+(ℓ²+b²)(dθ²+sin²θ dφ²); r(ℓ)=sqrt(ℓ²+b²)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| s | m | intervalo espaço-temporal; não confundir com o parâmetro espacial da pasta 15 |
| t | s | tempo coordenado |
| ℓ; b; r | m | distância própria, raio da garganta e raio areal |
| θ; φ | rad | ângulos esféricos |
| c | m/s | velocidade da luz |

## Hipóteses e domínio de validade

Métrica estática, esfericamente simétrica, b>0. Não descreve formação, energia de abertura ou elipse numa parede.

## Fundamentação e derivação

Forma da métrica de Ellis com c explícito; o artigo usa unidades geometrizadas. Máscara artística permanece fora da geometria.

## Exemplo de referência

Para b=1 m, r(0)=1 m e r(3 m)=sqrt(10) m≈3,162278 m.

## Verificação prevista

Conferir r mínimo em ℓ=0, simetria r(−ℓ)=r(ℓ) e comportamento r≈|ℓ| para grandes distâncias.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [James et al.: geometrias e óptica](https://arxiv.org/html/1502.03809v1) — N07.
- [NIST/CODATA: constantes](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) — N01.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
