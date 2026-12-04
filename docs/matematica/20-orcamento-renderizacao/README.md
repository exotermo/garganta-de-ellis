# Orçamento de pixels e integração

**Categoria:** Contabilidade de trabalho/memória. **Etapa:** P4/P7. **Módulo Rust proposto:** `render/profiling`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#20-orcamento-renderizacao) · [Catálogo](../README.md)

## Equações em texto

```text
N_pixels=WH; N_steps≤WH S_max; R_steps≤WH S_max f; T_frame=1000/f ms; B_frame=WH B_pixel
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| W; H | pixels | resolução interna |
| S_max | passos/raio | limite máximo de integração |
| f | quadros/s | taxa escolhida |
| T_frame | ms | orçamento temporal |
| B_pixel | bytes/pixel | tamanho lógico do formato |
| B_frame | bytes | payload antes de alinhamentos/driver |

## Hipóteses e domínio de validade

Limites de passos não equivalem a tempo de execução; RK4 possui múltiplas avaliações por passo. GPU pode adicionar alinhamento, buffers e armazenamento intermediário.

## Fundamentação e derivação

Contagem combinatória de pixels, passos e bytes; orçamento por frame é inverso da taxa.

## Exemplo de referência

320×240×600=46080000 passos/imagem; a 30 FPS, teto de 1382400000 passos/s. RGBA8: 307200 bytes/imagem.

## Verificação prevista

Medir por subsistema. Distinguir média/percentis, CPU/GPU/espera e payload/memória total. Não usar esse teto como benchmark.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [wgpu: limites](https://docs.rs/wgpu/30.0.0/wgpu/struct.Limits.html) — G02.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
