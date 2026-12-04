# 35 — Profundidade e espessura GPU

**Categoria:** aproximação de renderização / composição artística. [MathML](equacoes.mml) · [visualizar](../index.xhtml#35-rasterizacao-gpu).

O raio `r` é unitário na câmera, `c` é o centro da esfera nesse espaço e `r_s` é seu raio em metros. A diferença `q=c−r(r·c)` evita subtrair dois quadrados grandes para gotas pequenas. Aceitar apenas `Δ>0` e frente positiva. A profundidade frontal `Z` é distância no eixo forward, não distância radial.

A corda é `ℓ=clamp(t_solid−t_front,0,2√Δ)`. O peso `V_p/(4πr_s³/3)` evita que o raio artístico adicione volume nominal. A espessura soma contribuições sobrepostas: aproximação, não reconstrução volumétrica exata. `V_p=spacing³`.

O quadro conservador usa extensão vertical `e_quad=r_s f/max(c_z−r_s,0,001)·(1+||c_xy||/c_z)`, com `f=cot(FOV_y/2)`; horizontal divide pelo aspecto. Centros com `c_z≤r_s` são recortados. O fragmento testa a esfera exata; Z/1000 vai ao depth buffer, e a profundidade em metros fica em RGBA32Float.

O bilateral 7×7 soma apenas vizinhos cobertos; `dx,dy` usam pixels e `σ=1,2 spacing` usa metros. Mantém a máscara de cobertura. Normais, Fresnel e material seguem as famílias [33](../33-superficie-fluido/README.md) e [34](../34-optica-fluido/README.md). Interseções de planos/caixas seguem [29](../29-distancia-solidos/README.md); o dispositivo visual acrescenta uma esfera e um cilindro tampado orientado pela mira, sem alterar a cena física.

Exemplo independente: `c=(0,0,4) m`, `r=(0,0,1)`, `r_s=0,01 m`: `Δ=0,0001 m²`, frente `3,99 m`, corda `0,02 m`. RGBA16Float teria incremento de 3,90625 mm em [4,8); RGBA32Float evita essa quantização.

Referência: [NVIDIA, pp. 2–10](https://developer.download.nvidia.com/tools/docs/Fluid_Rendering_Alice.pdf). Código: [fluid.wgsl](../../../crates/portal-desktop/src/fluid.wgsl), [smooth.wgsl](../../../crates/portal-desktop/src/smooth.wgsl), [effects.rs](../../../crates/portal-desktop/src/effects.rs). Verificação gráfica explícita cobre oclusão e superfície visível.

