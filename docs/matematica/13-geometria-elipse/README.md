# Máscara e área da elipse

**Categoria:** Geometria da abertura artística. **Etapa:** P5. **Módulo Rust proposto:** `render/portal-mask`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#13-geometria-elipse) · [Catálogo](../README.md)

## Equações em texto

```text
a_e=H/2; b_e=W/2; (u/b_e)^2+(v/a_e)^2≤1; A_e=πa_e b_e
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| H; W | m | altura e largura |
| a_e; b_e | m | semieixo vertical e horizontal |
| u; v | m | coordenadas locais horizontais e verticais no plano |
| A_e | m² | área elíptica |

## Hipóteses e domínio de validade

Máscara plana em base ortonormal. Não é a garganta de Ellis e não certifica espaço livre na parede.

## Fundamentação e derivação

Reescalar o disco unitário pelos dois semieixos; Jacobiano constante a_e b_e fornece a área.

## Exemplo de referência

H=1,90 m e W=0,90 m: a_e=0,95 m, b_e=0,45 m e A_e≈1,343031 m².

## Verificação prevista

Centro incluído, bordas nos semieixos e pontos externos rejeitados. H/W devem ser positivos.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
