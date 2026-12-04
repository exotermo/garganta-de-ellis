# Gravidade uniforme

**Categoria:** Física conhecida com campo local simplificado. **Etapa:** P3. **Módulo Rust proposto:** `physics/gravity`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#01-gravidade-uniforme) · [Catálogo](../README.md)

## Equações em texto

```text
a_g = -g_n e_y; F_g = m a_g
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| g_n | m/s² | 9,80665 convencional |
| e_y | 1 | vetor unitário vertical positivo |
| m | kg | massa positiva |
| a_g; F_g | m/s²; N | aceleração e força |

## Hipóteses e domínio de validade

Campo constante, referencial local e +Y para cima. g_n é convencional, não medição da gravidade local.

## Fundamentação e derivação

A força decorre de F=m a; o vetor vertical define o sinal.

## Exemplo de referência

Para m=0,018 kg, F_y=-0,1765197 N.

## Verificação prevista

Conferir sinal e independência da aceleração em relação à massa. Desabilitar arrasto na referência.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [NIST: gravidade padrão](https://physics.nist.gov/cgi-bin/cuu/Value?gn%7Csearch_for=acceleration+gravity) — N02.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
