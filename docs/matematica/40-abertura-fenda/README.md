# 40 — Ruptura estreita e profundidade aparente

**Categoria:** aproximação de renderização / composição artística. [MathML](equacoes.mml) · [visualizar](../index.xhtml#40-abertura-fenda).

A é abertura em [0,1]; `σ_min=slit_width_ratio` define largura relativa inicial. Todos os parâmetros espaciais aqui são normalizados e adimensionais. t usa segundos simulados módulo 4096. A forma herda o tamanho global `sqrt(A)` e a animação de borda da família [36](../36-portal-dinamico/README.md).

A curva smoothstep sobe de largura mínima até 1 entre A=0,04 e A=0,85. A irregularidade j desaparece quando a fenda termina de alargar. O raio usado na máscara e na borda passa a ser ||v||; portanto, a máscara decorativa pode ter área diferente da elipse ideal usada no núcleo. Não amplia o alvo físico ou seu teste de cabimento.

`D=depth` comprime as coordenadas amostradas do atlas para dar sensação de profundidade. `rotated(v)` preserva a pequena advecção angular já documentada na família 36. O atlas usa `uv=clamp(0,48 throat+0,5;0,005;0,995)` e painéis de destino. Vermelho e azul usam deslocamentos opostos na direção v/||v||; verde mantém a coordenada central. O céu recebe fator de sombreamento `1−0,38 D max(1−r_v,0)`. A profundidade aparente não muda a métrica ou o cache de geodésicas.

Exemplos: com σ_min=0,08, em A≤0,04 a largura relativa é 0,08; em A=0,445, x=0,5 e a largura é 0,54; em A≥0,85 é 1. Em r_v=0,94, a franja máxima é 0,007 unidade UV. `enabled=false` restaura coordenadas originais, sem estreitamento, profundidade ou separação de cor.

Código: [rift.wgsl](../../../crates/portal-desktop/src/rift.wgsl), [composite.wgsl](../../../crates/portal-desktop/src/composite.wgsl), [referência da largura](../../../crates/portal-render/src/rift.rs). Verificação: monotonicidade e extremos da largura, ensaio de imagens e pausa. Este é um modelo artístico, sem demonstração de rasgo físico no espaço-tempo.

