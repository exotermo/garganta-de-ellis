# Mapa de consulta da óptica

**Categoria:** Aproximação numérica a validar. **Etapa:** P7. **Módulo Rust proposto:** `render/optics-cache`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#17-mapa-deflexao) · [Catálogo](../README.md)

## Equações em texto

```text
q0=ℓ0/b; j=L/b; F(q0,j,sign p0)=(d_out,region); d_interp=normalize((1-w)d0+w d1)
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| q0; j | 1 | coordenadas normalizadas da tabela |
| p0 | 1 | sentido radial inicial |
| F | mapa | direção no referencial local e classe de região |
| d_out; d0; d1 | 1 | direções unitárias na mesma base |
| w | 1 | peso em [0,1] |

## Hipóteses e domínio de validade

Somente geometria estática esférica normalizada. Interpolar apenas mesma região e ramo, com vetor intermediário não nulo; não atravessar fronteira crítica. Metadados incluem modelo, tolerância e versão da tabela.

## Fundamentação e derivação

Adimensionalizar as equações pelo raio b; F e a interpolação são escolhas de implementação, não resultados de desempenho comprovados. Normalizar a combinação evita direção com módulo incorreto.

## Exemplo de referência

ℓ0=3 m, b=1 m, L=0,5 m: q0=3 e j=0,5. Escalar todos os comprimentos por 2 preserva essas coordenadas.

## Verificação prevista

Comparar contra integração CPU; refinar perto de |j|=1. Orientação/FOV mudam raios de entrada; movimento radial muda q0. Não presumir cache válido após qualquer alteração de câmera.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [James et al.: geometrias e óptica](https://arxiv.org/html/1502.03809v1) — N07.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
