# 58 — Óptica da boca líquida

**Categoria:** física conhecida (película fina, Fresnel, ondas de flexão, deflexão de Ellis) aplicada a uma hipótese de projeto, introduzida na 0.12.0. [MathML](equacoes.mml) · [visualizar](../index.xhtml#58-optica-liquida).

Até a 0.11.0, a boca era desenhada como um anel neon com um céu dentro, e a luz em volta era desviada por uma tela de fase artística (família [40](../40-abertura-fenda/README.md)). Nada disso dependia do líquido.

Agora a boca é tratada como o que o projeto diz que ela é: **uma película livre do gel**, de espessura `h_p` (família [57](../57-portal-moldado/README.md)), esticada sobre a garganta. A luz que chega nela:

- reflete nas duas faces da película, com interferência entre elas (película fina);
- atravessa e mostra a vista da garganta (o destino, ou o céu de Ellis sem rede);
- é absorvida pelo gel na espessura atravessada;
- é desviada em volta da boca pela garganta de Ellis.

As ondas que o impacto deixa na película inclinam a normal e fazem a reflexão tremer. Na borda, o menisco curva a película para a face e espelha a luz de um leque largo de direções. O brilho do campo virou um traço fraco sobre o menisco.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `n` | índice de refração do gel (`render.liquid.index_of_refraction`) | — |
| `h` | espessura da película, `h = V/A` (família 57) | m |
| `λ` | comprimento de onda da luz: 650, 550 e 450 nm para R, G e B | m |
| `θ_i`, `θ_t` | ângulos de incidência e de refração, `n sin θ_t = sin θ_i` | rad |
| `r_s`, `r_p` | coeficientes de Fresnel de uma face, polarizações s e p | — |
| `δ` | defasagem entre as duas faces, `δ = 4π n h cos θ_t/λ` | rad |
| `R` | refletância da película | — |
| `μ_a` | absorção do gel por canal (`render.liquid.absorption_m_inv`) | 1/m |
| `σ`, `ρ` | tensão superficial e densidade do gel | N/m, kg/m³ |
| `c` | velocidade das ondas de flexão da película | m/s |
| `k`, `Λ` | número de onda e comprimento das ondulações, `k = 2π/Λ` | 1/m, m |
| `μ` | viscosidade aparente de Herschel–Bulkley na taxa `γ̇ ≈ ω` | Pa·s |
| `Γ` | amortecimento das ondulações | 1/s |
| `ℓ_c` | comprimento capilar, largura do menisco | m |
| `ρ_E` | parâmetro de impacto em raios da garganta de Ellis | — |
| `q` | `throat_ratio`: semieixo da boca ÷ raio da garganta (`render.rift.throat_ratio`) | — |
| `α` | deflexão total de um raio pela garganta | rad |
| `K(k)` | integral elíptica completa de primeira espécie | — |

## Equações

1. **Uma face (Fresnel dielétrico).**
   - `r_s = (cos θ_i − n cos θ_t)/(cos θ_i + n cos θ_t)`.
   - `r_p = (n cos θ_i − cos θ_t)/(n cos θ_i + cos θ_t)`.
2. **Película livre (Airy).** As duas faces somam reflexões múltiplas:
   - `R_j = 4 r_j² sin²(δ/2) / ((1 − r_j²)² + 4 r_j² sin²(δ/2))`, para `j = s, p`;
   - `R = (R_s + R_p)/2`, luz não polarizada;
   - a película é calculada separadamente em 650, 550 e 450 nm, e é daí que vem a cor da interferência;
   - na média sobre a fase, `⟨R⟩ = 2R₁/(1 + R₁)`, com `R₁ = r²` de uma face: é o resultado de duas faces sem interferência.
3. **Luz que atravessa (Beer–Lambert).** `T = (1 − R) exp(−μ_a h/cos θ_t)`. A cor final é `R · sala + T · garganta`.
4. **Ondas de flexão da película livre** (Taylor, 1959). A película tem duas faces livres e massa por área `ρh`:
   - `c = √(2σ/(ρ h))`, sem dispersão;
   - o impacto lança três comprimentos `Λ = 30, 17 e 11 cm`, com frente que avança a `c`;
   - `Γ = 2 (μ/ρ) k²`, com `μ = τ_y/γ̇ + K γ̇^(n_HB−1)` e `γ̇ ≈ ω = c k`;
   - a ondulação inclina a normal pela derivada radial `∂w/∂r = A k cos(k(r − ct)) e^(−Γt)`, com `A = 2 mm · Λ/30 cm` (escolha visual).
5. **Menisco.** A película encontra a face numa faixa de largura `ℓ_c = √(σ/(ρ g))`. Ali a normal se curva para fora, e a reflexão mistura o ambiente de um leque de direções.
6. **Lente da garganta de Ellis.**
   - **Deflexão total** de um raio que passa a `ρ_E` raios da garganta, das geodésicas nulas de Ellis (família [14](../14-metrica-ellis/README.md)): `α(ρ_E) = 2 K(1/ρ_E) − π`, para `ρ_E > 1`.
   - **Longe da garganta**, `α → π/(4 ρ_E²)`.
   - **Escala.** Em volta da boca, `ρ_E = q r`, com `r` a distância normalizada pela elipse no plano `Π` da boca (`r = 1` na borda).
   - **Profundidade.** A deflexão acumula em torno do plano de maior aproximação com peso `(1 + z/√(z² + b²))/2`. Um objeto a uma profundidade `z` atrás do plano (`z < 0` à frente), com `b` o parâmetro de impacto em metros, aparece deslocado para a garganta por `Δ = α (z + √(z² + b²))/2`: nada muito à frente, `α b/2` sobre o plano, `α z` bem atrás.
   - **Junção.** `α` é multiplicado por `smoothstep(1; 1,6; r)` junto à borda e apagado entre `ρ_E = 12` e `20`, para emendar com o mapa rígido do interior e com o fundo sem cortes (escolha de projeto).

## Hipóteses e limites

- **A boca é uma hipótese.** A película, a garganta e o campo são regras do projeto. A física real usada aqui (Fresnel, Airy, Beer–Lambert, ondas de película livre, geodésicas de Ellis) só diz como a luz se comportaria *se* a boca fosse assim. Nada disso é previsão de um wormhole real.
- **Desvio do plano.** O plano da 0.12.0 previa a dispersão de águas profundas `ω² = g k + σ k³/ρ`. Ela vale para um líquido sobre um fundo, mas a boca é uma película fina com as duas faces livres, sem volume embaixo, e é por isso que se usa `c = √(2σ/(ρh))`. A viscosidade de Herschel–Bulkley na taxa `ω` é uma aproximação de ordem de grandeza.
- **O raio da garganta** (`q`, padrão 2) é um parâmetro livre da hipótese. Com a garganta do tamanho da boca (`q → 1`), a deflexão na borda diverge e a imagem se dobra em várias cópias. Com `q = 2`, a borda desvia `α(2) = 0,230 rad`.
- **A lente atua de um lado só.** A deflexão vale de um lado da boca: o lado para onde a marca olha e, com rede, a frente da saída. O interior continua com o mapa rígido da travessia (família 57), para que a imagem e o corpo concordem.
- **O resto do raio é reto.** A lente desvia o raio uma vez, no plano da boca mais próxima; o percurso depois dela é reto. Não há anel de Einstein completo nem imagens de ordem superior.
- **Nível de detalhe.** Sem polarização residual entre quadros, sem dispersão cromática do gel e sem cáusticas.
- **O brilho do campo** sobre o menisco é decorativo, mais fraco que o neon anterior.
- **A lente artística** da família 40 continua disponível com `render.rift.lens = "artistic"`.

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): `n = 1,333`, `h = 30 ml / 3,07876 m² = 9,7442 µm`, `σ = 0,06 N/m`, `ρ = 1200 kg/m³`, `τ_y = 60 Pa`, `K = 6 Pa·sⁿ`, `n_HB = 0,45`.

- **Uma face, incidência normal.** `R₁ = ((n−1)/(n+1))² = 0,020373`. A média da película é `2R₁/(1+R₁) = 0,039933`.
- **Película em incidência normal.** `R = 0,00096` (650 nm), `0,03647` (550 nm) e `0,04588` (450 nm): reflexo fraco e azulado.
- **Película rasante** (`cos θ_i = 0,1`). `R ≈ 0,893`, `0,897` e `0,895`: a boca vira espelho vista de lado.
- **Ondas.**
  - `c = √(2 · 0,06/(1200 · 9,7442 µm)) = 3,20352 m/s`.
  - Em `Λ = 30 cm`: `ω = 67,094 rad/s`, `μ = 1,4878 Pa·s`, `Γ = 1,0877 s⁻¹`. A onda some em cerca de 0,92 s.
  - Em 17 e 11 cm: `Γ = 2,143` e `3,642 s⁻¹`.
- **Menisco.** `ℓ_c = √(0,06/(1200 · 9,80665)) = 2,258 mm`.
- **Deflexão de Ellis.**
  - `α(1,5) = 0,47774`, `α(2) = 0,22991`, `α(3) = 0,09318` e `α(10) = 0,00790 rad`.
  - O limite `π/(4ρ²)` dá `0,19635` em `ρ = 2` e `0,00785` em `ρ = 10`.
- **Deslocamento visto.** Com `q = 2`, um raio rente à borda (`b = 0,7 m`) desloca em `α b/2 = 0,0805 m` o que está sobre o plano, e em `Δ = 2,302 m` o que está 10 m atrás.

## Código e testes

Código:

- referência na CPU (`elliptic_k`, `ellis_deflection`, `film_reflectance`, `film_wave_speed`, `film_wave_damping`, `mouth_film_thickness`) em [mouth_optics.rs](../../../crates/portal-render/src/mouth_optics.rs);
- os uniformes das bocas abertas, até 8 com 9 vetores cada, em `mouth_uniforms` de [effects.rs](../../../crates/portal-desktop/src/effects.rs);
- a mancha molhada sobre parede, chão e caixas (`mouth_wets`), a película (`film_reflectance`, `mouth_membrane`), as ondas (`mouth_ripple_slope`), a vista da garganta e da saída (`mouth_connected_view`, `mouth_exit_view`) e a lente (`ellis_ray`) em [mouth.wgsl](../../../crates/portal-desktop/src/mouth.wgsl).

Testes:

- [mouth_optics.rs](../../../crates/portal-render/src/mouth_optics.rs):
  - `K` contra valores tabelados;
  - `α` contra o traçador de geodésicas nulas de Ellis em `ρ = 1,5`, `2` e `3`, e o limite distante;
  - média `2R/(1+R)` e reflexo rasante maior que 0,8;
  - velocidade e amortecimento do perfil co2;
- `a_molded_mark_wets_the_crate_and_several_mouths_are_drawn_at_once` em [gpu.rs](../../../crates/portal-desktop/src/gpu.rs), teste gráfico `ignored`:
  - a marca molha o topo e a frente da caixa e muda os pixels dela;
  - duas marcas a mais no chão aparecem ao mesmo tempo;
- `connected_fronts_preserve_perspective_and_back_faces_stay_opaque`: a lente de Ellis muda a frente das duas bocas sem mexer no interior nem no verso.
