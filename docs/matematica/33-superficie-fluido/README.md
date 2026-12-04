# 33 — Profundidade e reconstrução de superfície

**Categoria:** reconstrução visual no espaço da imagem. [MathML](equacoes.mml) · [visualizar](../index.xhtml#33-superficie-fluido).

| Símbolo | Significado |
|---|---|
| `z`, `z_front`, `r` | Profundidade do centro, da frente e raio do splat, em metros |
| `q` | Distância radial normalizada no disco projetado |
| `D` | Espessura óptica aproximada em metros |
| `w_ij`, `σ` | Peso bilateral e escala de profundidade em metros |
| `N` | Normal unitária reconstruída e orientada para a câmera |

```text
z_front = z − r sqrt(1−q²), q < 1
D = Σ [2r sqrt(1−q²) V_p / ((4/3)πr³)]
w_ij = exp(−(Δx²+Δy²)/18 − (z_j−z_i)²/(2σ²))
z_smooth = Σ(w_ij z_j)/Σw_ij; σ = 1,2 ℓ
N = normalize(∂p_up × ∂p_right)
desenhar somente onde z_fluid < z_solid
```

O pipeline de profundidade, filtro bilateral e normais por reconstrução segue a organização apresentada por [Simon Green, NVIDIA, 2010](https://developer.download.nvidia.com/presentations/2010/gdc/Direct3D_Effects.pdf). Nossa implementação é CPU, com splats isotrópicos; não implementa elipsoides anisotrópicos ou fluxo de curvatura.

O raio visual padrão é `0,95 ℓ`; o raio usado na colisão é `0,48 ℓ`. O fator `V_p/volume_esfera` pondera a espessura pela contribuição nominal, em vez de tratar todo splat aumentado como volume adicional. Sobreposições, perspectiva e superfícies ocultas ainda tornam `D` uma aproximação; não é uma medição exata do caminho dentro de uma malha fechada.

O filtro usa uma janela 9×9 por passagem, três passagens por padrão, sem preencher pixels fora da silhueta existente. Posições são reconstruídas a partir da profundidade e da câmera pinhole. Diferenças muito grandes de profundidade são descartadas ao estimar normais, reduzindo conexões indevidas entre superfícies distantes. Um mínimo de cobertura de 0,8 pixel mantém gotas subpixel visíveis; essa é uma escolha de rasterização, não aumento físico do volume.

Exemplo: no centro do splat, `q=0`, logo a profundidade frontal é `z−r` e a corda não ponderada tem comprimento `2r`. Na borda `q=1`, a contribuição se anula. Nenhum fragmento atravessa o teste de profundidade de um sólido que esteja à frente. Os testes verificam oclusão, estado opaco do framebuffer e ausência de mutação da simulação quando se redesenha.

Código: [liquid_surface.rs](../../../crates/portal-render/src/liquid_surface.rs) e [testes](../../../crates/portal-render/tests/liquid.rs). O método depende da câmera e não representa topologia interna, múltiplas camadas refrativas ou interfaces fora da tela.
