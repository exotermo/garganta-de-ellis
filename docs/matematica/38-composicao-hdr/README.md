# 38 — Bloom, compressão tonal e composição sRGB

**Categoria:** aproximação de renderização / composição artística. [MathML](equacoes.mml) · [visualizar](../index.xhtml#38-composicao-hdr).

Cores usam RGB linear. O primeiro bloom extrai valores acima de 1 e filtra em meia resolução; o segundo filtra novamente, sem extração. Ambos usam 49 amostras, offsets de dois texels e pesos gaussianos positivos normalizados. Tamanho menor usa divisão inteira com arredondamento para cima. Bordas do sampler usam clamp.

A vinheta multiplica a cena somada ao bloom. O tone map `x/(1+x)` limita a faixa; não é um modelo de exposição de câmera física. O overlay sRGB é decodificado pela textura e misturado depois, sem sofrer bloom/vinheta. A saída sRGB do alvo faz a codificação final uma vez; a lei por partes está em [34](../34-optica-fluido/README.md).

A estimativa de memória soma três alvos RGBA32Float, Z32, espessura e cena RGBA16Float, dois bloom em meia resolução e overlay RGBA8. `M≈76WH` bytes exclui atlas, instâncias, backbuffers, readback, padding e overhead do driver. Upload por quadro: 32 bytes por partícula N, 1424 bytes de uniformes, 4WH bytes de texto transparente.

Exemplos: para C=(4;2;0,5), bright=(3;1,5;0,375). Uma entrada uniforme sobrevive ao filtro normalizado. Sem vinheta, bloom ou HUD, x=3 resulta em 0,75 linear. Em 960×640, a estimativa das texturas é 46.694.400 bytes ≈44,53 MiB.

Código: [bloom.wgsl](../../../crates/portal-desktop/src/bloom.wgsl), [post.wgsl](../../../crates/portal-desktop/src/post.wgsl), [effects.rs](../../../crates/portal-desktop/src/effects.rs). Teste GPU cobre leitura BGRA→RGBA e marcador do overlay depois do tone map. Não é uma medição de VRAM no aparelho.

