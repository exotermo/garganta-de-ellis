# 53 — Fragmentação do jato, respingo e mancha no impacto

**Categoria:** modelo visual do fluido (0.11.0), com correlações conhecidas e reologia não calibrada. [MathML](equacoes.mml) · [visualizar](../index.xhtml#53-jato-respingo).

Até a 0.10.0, o gel engrossava com a deformação (`n=1,6`). Para ele, `Oh≈360`: o jato nunca se quebrava e o impacto nunca respingava ([família 51](../51-pelicula-molhamento/README.md)). Nos perfis do aparelho, o fluido agora é um gel com tensão de escoamento, do tipo Carbopol (Herschel–Bulkley, [família 54](../54-pelicula-escoamento/README.md)). Parado, ele é firme; sob o cisalhamento do jato e do impacto, a viscosidade cai a centésimos de Pa·s. Por isso, as mesmas correlações que antes diziam "nada acontece" agora dizem que o jato se fragmenta e o impacto respinga.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `τ_y`, `K`, `n` | tensão de escoamento, consistência e índice de Herschel–Bulkley | Pa, Pa·sⁿ, — |
| `μ`, `γ̇` | viscosidade aparente e taxa de cisalhamento, `γ̇=v/d` | Pa·s, 1/s |
| `ρ`, `ρ_l`, `ρ_g` | densidade do líquido e do ar | kg/m³ |
| `σ` | tensão superficial (`fluid.surface_tension_n_m`, suposta) | N/m |
| `d` | diâmetro do jato, ou de uma partícula `d_p=(6V_p/π)^{1/3}` | m |
| `We_g`, `We`, `Re`, `Oh` | Weber do ar, Weber, Reynolds e Ohnesorge | — |
| `L` | comprimento do núcleo intacto do jato | m |
| `θ` | ângulo do cone de spray | rad |
| `K` (Mundo) | número de respingo `We^{1/2}Re^{1/4}` | — |
| `f` | fração das partículas que sai em respingo | — |
| `N` | partículas por gota de spray ou de respingo (6) | — |
| `β`, `a` | fator de espalhamento e raio da mancha de cada partícula | —, m |
| `h`, `R` | altura da calota e raio da esfera que a desenha | m |

## Modelo

1. **Quebra do jato.** O ar arranca gotas da coluna quando o Weber do ar passa do crítico de Pilch e Erdman, corrigido pela viscosidade: `We_g > 12(1+1,077 Oh^{1,6})`. O núcleo continua intacto por `L=C d √(ρ_l/ρ_g)` (Reitz), com `C=10` (a faixa publicada vai de 7 a 16). Cada partícula ganha um tempo de quebra `L/v`, com ±25 % de variação determinística, para a frente de quebra ficar irregular.
2. **Cone de spray.** Ao se quebrar, a partícula ganha uma velocidade lateral de até `v tan(θ/2)`, pela relação de Reitz e Bracco para um bocal com `L_n/d=4`. As partículas se quebram em grupos de `N=6`, que seguem juntos como uma gota.
3. **Respingo.** No impacto contra uma superfície, `K=We^{1/2}Re^{1/4}` (Mundo et al., 1995) usa a velocidade normal, o diâmetro da partícula e a viscosidade na taxa do impacto. Acima de `K_c=57,7` e com `Oh<1`, uma fração `f=0,35(1−57,7/K)` dos grupos é lançada como gotas: 20 % a 50 % da velocidade normal, de 10° a 40° acima da superfície e com azimute espalhado. O resto molha a superfície. O sorteio é determinístico, por um hash do número do grupo.
4. **Mancha de cada gota.** Uma gota que molha a superfície se espalha até `β d_g` (Laan et al., 2014), com `d_g=N^{1/3}d_p`. As `N` partículas dividem essa área, e cada uma cobre um disco de raio `a=β d_g/(2√N)`, nunca menor que o raio da partícula.
5. **Calota.** A partícula que molha a superfície é desenhada como uma gota pousada: uma calota esférica de base `a` e volume igual ao da partícula. A altura `h` é a raiz real de `π h(3a²+h²)/6=V_p`, pelo método de Newton. O renderer desenha a esfera de raio `R=(a²+h²)/(2h)`, com o centro dentro da superfície, e a superfície corta o resto. Assim, a mancha cobre a área real do líquido espalhado com a espessura real, muito menor que o tamanho de uma partícula.

## Hipóteses e limites

- A reologia, `σ` e os parâmetros do bocal não foram medidos. As correlações de quebra e de respingo foram ajustadas para líquidos newtonianos. Para o gel, entram com a viscosidade aparente na taxa do evento, o que é uma aproximação.
- O critério de Mundo vale para gotas pouco viscosas. Com `Oh≥1` a gota só se deposita. Sem esse limite, o gel antigo (`Oh≈304`) "respingaria" com `K≈300`.
- A fração máxima de 0,35 é uma escolha visual dentro da faixa de 0,2 a 0,8 publicada para gotas. Ela fica baixa porque a tensão de escoamento e a película já depositada amortecem o respingo.
- O tamanho das gotas é o de 6 partículas (~0,23 ml), não o diâmetro de Sauter real. As gotas de spray de verdade são menores e mais numerosas.
- A calota só muda o desenho: a física continua com partículas esféricas.

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): 30 ml, 768 partículas, 38,78 m/s, descarga de 12 ms, `τ_y=60 Pa`, `K=6 Pa·sⁿ`, `n=0,45`, `σ=0,06 N/m`, ar a 1,225 kg/m³.

- **Jato:**
  - `d=√(4V/(π v t))=9,0594 mm` e `μ=0,074382 Pa·s`;
  - `Oh=0,092099`, `We_g=278,22`, acima do crítico de 12,285, então o jato se quebra;
  - `L=2,8355 m` (73,1 ms de voo) e `θ/2=1,6114°`.
- **Impacto de uma partícula a 36 m/s:**
  - `d_p=4,2097 mm`, `μ=0,048276 Pa·s`;
  - `Re=3767,1`, `We=109116`, `K=2587,9` e `Oh=0,087687`;
  - `f=0,34220`.
- **Mancha:**
  - gota de 6 partículas, `d_g=7,6496 mm`, `Re=4717,3`, `P=6726,6`;
  - `β=5,3484`, ou seja, `D_max=4,0913 cm`;
  - cada partícula cobre `a=8,3513 mm`, numa calota de `h=0,35634 mm` (esfera de `R=9,8039 cm`).
- **Gel antigo, no mesmo impacto:** `K=300,47`, mas `Oh=304,12`, então só se deposita.

## Código e testes

Código: `Rheology`, `splash_fraction`, `cap_height`, `Fluid::splat` e a quebra e o respingo em `Fluid::step` e `LiquidEffects::observe`, em [liquid.rs](../../../crates/portal-render/src/liquid.rs). A calota é desenhada em [fluid.wgsl](../../../crates/portal-desktop/src/fluid.wgsl), [effects.rs](../../../crates/portal-desktop/src/effects.rs) e [liquid_surface.rs](../../../crates/portal-render/src/liquid_surface.rs).

Testes em [liquid.rs](../../../crates/portal-render/tests/liquid.rs):

- critérios de Reitz, Pilch–Erdman e Mundo, e o limite `Oh≥1`;
- volume e geometria da calota;
- o disparo do perfil se quebra por inteiro, respinga no chão e deixa película parada na parede.
