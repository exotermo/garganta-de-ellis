# Volume, massa e esfera equivalente

**Categoria:** Geometria e modelo efetivo. **Etapa:** P3. **Módulo Rust proposto:** `physics/ballistics`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#03-volume-massa-gota) · [Catálogo](../README.md)

## Equações em texto

```text
V[m³]=V[mL]×10^-6; m=ρV; r_d=(3V/(4π))^(1/3); A=πr_d²
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| V_SI | m³ | volume convertido |
| V_mL | mL | valor de entrada |
| ρ | kg/m³ | densidade do fluido |
| m | kg | massa equivalente |
| r_d; A | m; m² | raio e área frontal |

## Hipóteses e domínio de validade

Volume/densidade positivos. Esfera equivalente para a dose inteira não resolve fragmentação nem comprova gota real.

## Fundamentação e derivação

Rearranjo do volume de esfera e massa=densidade×volume; derivação geométrica própria.

## Exemplo de referência

15 mL = 1,5e-5 m³; a 1200 kg/m³: 0,018 kg, r_d≈0,015299 m e A≈7,35335e-4 m².

## Verificação prevista

Conferir conversão de unidade e reconstruir V=4πr_d³/3. Área de arrasto é frontal, não a área total da esfera.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
