# 34 — Reflexão, refração e absorção do líquido

**Categoria:** material dielétrico e aproximações de composição visual. [MathML](equacoes.mml) · [visualizar](../index.xhtml#34-optica-fluido).

`N` é a normal, `V` aponta da superfície para a câmera, `η≥1` é o índice do líquido relativo ao ar, `c_i=N·V`, `D` é a espessura da pasta [33](../33-superficie-fluido/README.md), `L` usa metros e `σ_a` usa m⁻¹ por canal RGB.

```text
c_t = sqrt(1 − (1−c_i²)/η²)
F = ½ [((c_i−ηc_t)/(c_i+ηc_t))² + ((ηc_i−c_t)/(ηc_i+c_t))²]
R = 2N(N·V) − V
T = −V/η + (c_i/η−c_t)N
L = D/max(|N·T|,0,2)
Tr = exp(−σ_a L)
C_out = F C_env + (1−F)[Tr C_refracted + (1−Tr) C_scatter] + C_GGX
```

Snell e Fresnel dielétrico são descritos pelo [PBRT 4](https://www.pbr-book.org/4ed/Reflection_Models/Specular_Reflection_and_Transmission); a atenuação exponencial por caminho homogêneo aparece em [Transmittance](https://www.pbr-book.org/4ed/Volume_Scattering/Transmittance). O limite angular de 0,2 para o caminho, a cor de espalhamento e a amostragem da imagem refratada são escolhas aproximadas desta implementação.

O material padrão usa `η=1,333` e absorção `(8;1;3) m⁻¹`, apenas como aparência ilustrativa. Não são medições do fluido do projeto. A refração desloca a amostra do fundo conforme a direção transmitida e a espessura estimada; quando a amostra pertencer a sólido à frente do líquido, preserva o fundo local. A reflexão usa ambiente procedural; não rastreia reflexos de toda a cena.

O brilho direto usa distribuição GGX: `α²=roughness⁴`, `D_GGX=α²/[π((N·H)²(α²−1)+1)²]`, com fator de máscara Schlick–Smith `G(c)=c/[c(1−k)+k]`, `k=(roughness+1)²/8`. A cor linear é comprimida por `x/(1+x)` e codificada em sRGB. Sombras de contato são projetadas e aproximadas; não há cáusticas, iluminação global ou espuma física.

Essas expressões também estão no MathML: `a` é roughness, `n_h=N·H`, `n_l=max(N·Light,0)`, `n_v=max(N·V,0)` e `v_h=max(V·H,0)`. O termo direto usa `C_light D_GGX G(n_l)G(n_v)F(v_h)/(4 max(n_v,10⁻⁴))`, já com o cosseno de iluminação incorporado. A conversão sRGB é aplicada por partes após a compressão tonal, seguida de clamp, escala por 255 e arredondamento.

Exemplos: incidência normal com `η=1,333` dá `F≈0,02037`. Com `σ_a=2 m⁻¹`, caminho de zero transmite 1 e caminho de 1 m transmite `exp(−2)≈0,135335`. Os testes conferem esses limites e o aumento da reflexão em incidência rasante.

Código: [material e superfície](../../../crates/portal-render/src/liquid_surface.rs), [testes](../../../crates/portal-render/tests/liquid.rs). Esta renderização melhora a aparência do efeito; não valida a óptica real de um fluido sem dados materiais.

A película fina que fica numa superfície (0.10.0) quase não aparece por estas equações: com 3 mm, ela transmite quase tudo. O que se vê é o escurecimento da superfície molhada, descrito na [família 51](../51-pelicula-molhamento/README.md).
