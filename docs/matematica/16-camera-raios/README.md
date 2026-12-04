# Câmera e condições iniciais dos raios

**Categoria:** Projeção geométrica e base local. **Etapa:** P6. **Módulo Rust proposto:** `render/camera`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#16-camera-raios) · [Catálogo](../README.md)

## Equações em texto

```text
nx=2(i+0.5)/W-1; ny=1-2(j+0.5)/H; a=W/H; q=nx a tan(fy/2)e_right+ny tan(fy/2)e_up+e_forward; d=q/||q||; L=r0 sinα; p0=cosα
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| i; j | inteiros | coluna/linha iniciando em zero, amostra no centro do pixel |
| W; H | pixels | dimensões positivas |
| f_y | rad | campo de visão vertical em (0,π) |
| a; n_x; n_y | 1 | aspecto e coordenadas normalizadas |
| e_right; e_up; e_forward | 1 | base ortonormal de câmera no mundo |
| d | 1 | direção unitária de traçado |
| r0; L | m | raio areal da câmera e parâmetro angular |
| α; p0 | rad; 1 | ângulo local em relação ao sentido +ℓ e derivada radial inicial |

## Hipóteses e domínio de validade

Câmera pinhole. Converter a direção mundial à base radial local de Ellis antes de calcular α. O plano orbital e sinal de L são escolhidos consistentemente por raio.

## Fundamentação e derivação

Mapear centro do pixel ao plano de imagem, combinar a base e normalizar. As condições de Ellis vêm de decompor uma direção unitária em componentes radial/tangencial.

## Exemplo de referência

320×240: aspecto=4/3. Em 319×239, pixel central (159,119) tem nx=ny=0. Na resolução par, o eixo óptico fica entre pixels.

## Verificação prevista

Direções unitárias, simetria, base não degenerada e p0²+L²/r0²=1. Texturas numeradas verificam espelhamento.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).

No modo de controles por toque (0.7.1), a altura de câmera é a altura do viewport superior: `H_view=0,48 H_imagem`. A projeção usa aspecto `W/H_view`; coordenadas de Y são relativas a esse viewport. A cena e os billboards de partículas são projetados nessa região, enquanto o painel usa a imagem inteira. O modo normal mantém `H_view=H_imagem`. Isso altera apresentação, sem alterar geodésicas ou balística.
