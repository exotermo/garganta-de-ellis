# 54 — Película com tensão de escoamento e absorção pela abertura

**Categoria:** modelo visual do fluido (0.11.0) e uma regra de projeto. [MathML](equacoes.mml) · [visualizar](../index.xhtml#54-pelicula-escoamento).

Esta família amplia a [família 51](../51-pelicula-molhamento/README.md). O fluido passa a ser de Herschel–Bulkley, `τ = τ_y + K γ̇ⁿ`. A película fica parada enquanto o próprio peso não vence a tensão de escoamento; quando vence, escorre e pinga. Com `τ_y=0`, todas as fórmulas voltam às da família 51.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `τ_w` | tensão na parede sob a película | Pa |
| `g_t` | gravidade projetada na face | m/s² |
| `δ` | espessura local da película | m |
| `δ_c` | espessura de escoamento, `τ_y/(ρg)` numa parede vertical | m |
| `ξ`, `δ_s` | fração de escoamento e espessura da camada cisalhada | —, m |
| `u_p`, `u` | velocidade do "tampão" e velocidade média de drenagem | m/s |
| `N_i` | partículas que molham a mesma face no suporte `h` | — |
| `V_p`, `ℓ`, `h` | volume, espaçamento e suporte `2,1ℓ` das partículas | m³, m, m |
| `A`, `σ` | abertura do portal e largura relativa da fenda ([família 40](../40-abertura-fenda/README.md)) | — |
| `a`, `b` | semieixos da abertura | m |

## Modelo

1. **Escoamento.** Numa película de espessura `δ`, a tensão na parede é `τ_w=ρ g_t δ`. Se `τ_w≤τ_y`, a película não drena. Se `τ_w>τ_y`:
   - a camada de baixo, `δ_s=δ(1−ξ)` com `ξ=τ_y/τ_w`, é cisalhada;
   - a camada de cima anda como um tampão rígido a `u_p=n/(n+1)(ρg_t/K)^{1/n}δ_s^{(n+1)/n}`;
   - integrando o perfil, a velocidade média é `u=u_p(1−(1−ξ)n/(2n+1))`.
2. **Relaxação.** A velocidade tangencial tende a `u` com `τ_v=ρδ²/μ`, onde `μ=τ_y/γ̇+Kγ̇^{n−1}` é a viscosidade aparente. Quando a película desacelera, `τ_y/γ̇` cresce sem limite e ela para em poucos milissegundos.
3. **Espessura local.** `δ_i=N_i V_p/(πh²)`: o volume das partículas da mesma face dentro do suporte, dividido pela área do disco do suporte. As partículas da película podem se empilhar a até 3ℓ acima da face. No chão, a gravidade normal comprime as camadas de cima.
4. **Pingar.** Onde o líquido se acumula até `δ>δ_c`, a película escorre. Ao passar da borda da face, ou a mais de 3ℓ dela, ela se solta e cai.
5. **Absorção pela abertura (regra de projeto).** A marca de fluido é a âncora do campo. Quando a boca se abre, ela substitui a parede onde cresce, e a película ali perde o apoio. A película da parede-alvo dentro de `(x/(aσ√A))²+(y/(b√A))²≤1`, em torno do centro da abertura, é absorvida pela boca. Enquanto a abertura ainda é fenda, só a faixa da fenda absorve.
6. **Desempenho.** As partículas assentadas atualizam a espessura a cada 8 subpassos (33 ms). Nos subpassos sem sólido por perto, o raio de colisão é dispensado por um teste conservador de distância aos planos e às caixas. No limite de partículas, a mais antiga já assentada dá lugar à nova.

## Hipóteses e limites

- Película fina sobre face plana, sem ângulo de contato nem filetes. A espessura vem da contagem de partículas, com o ruído de uma estimativa discreta.
- `τ_y=60 Pa`, `K=6 Pa·sⁿ` e `n=0,45` imitam um gel de Carbopol, mas não foram medidos.
- A absorção pela abertura é uma regra do projeto. Não há física conhecida para um portal, e o líquido não atravessa o par.

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): `ρ=1200 kg/m³`, `τ_y=60 Pa`, `K=6 Pa·sⁿ`, `n=0,45`.

- **Espessura de escoamento:** `δ_c=60/(1200·9,80665)=5,0986 mm`. Uma camada de uma partícula (`ℓ=3,3930 mm`) fica parada; com 1,5 camada, o gel escorre.
- **Película de 8 mm numa parede vertical:**
  - `ξ=0,63732`;
  - `u_p=4,2913 cm/s`;
  - `u=3,9227 cm/s`.
- **Contagem de uma monocamada:** com `h=2,1ℓ`, o disco do suporte tem `πh²/ℓ²=13,854` áreas `ℓ²`. Uma monocamada compacta dá `δ≈1,15ℓ`.

## Código e testes

Código: `FilmFlow::drainage_at` e `velocity`, a espessura local, `Clearance` e `LiquidEffects::absorb_into_opening`, em [liquid.rs](../../../crates/portal-render/src/liquid.rs). Configuração: `fluid.yield_stress_pa` e `fluid.surface_tension_n_m` em [config.rs](../../../crates/portal-core/src/config.rs).

Testes em [liquid.rs](../../../crates/portal-render/tests/liquid.rs):

- a película fica parada abaixo de `δ_c`, escorre acima com a fórmula acima e para em 0,1 s;
- a película de Nusselt com `τ_y=0`;
- o disparo do perfil deixa película parada fora da boca, e nenhuma dentro.
