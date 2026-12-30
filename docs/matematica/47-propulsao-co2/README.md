# 47 — Propulsão por CO₂ regulado

[MathML](equacoes.mml) · [Visualização](../index.xhtml#47-propulsao-co2) · [Contrato](../../dispositivo-mao.md)

Um cartucho de CO₂ alimenta um regulador. O gás regulado empurra a dose de fluido por um bocal. Este é um modelo simples de engenharia, independente do orçamento fictício do campo. Ele não foi calibrado com medições.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `T` | temperatura ambiente, também a do cartucho | K |
| `T_c`, `p_c` | ponto crítico do CO₂: 304,1282 K e 7,3773 MPa | K, Pa |
| `a_1..a_4` | −7,0602087; 1,9391218; −1,6463597; −3,2995634 | — |
| `m` | massa de CO₂ restante no cartucho | kg |
| `R` | constante do CO₂: 8,31446/0,0440095 = 188,924 | J/(kg·K) |
| `V_c` | volume interno do cartucho | m³ |
| `V_s` | volume preenchido por disparo: dose + volume morto | m³ |
| `p_reg`, `p_min` | ajuste do regulador e mínimo aceito, ambos manométricos | Pa |
| `p_amb` | pressão ambiente (`environment.pressure_pa`) | Pa |
| `C_d` | coeficiente de descarga do bocal | — |
| `ρ`, `m_d` | densidade e massa da dose | kg/m³, kg |
| `M` | massa do aparelho, usada no recuo | kg |

## Modelo

1. **Pressão de vapor.** A equação auxiliar de Span e Wagner (1996, eq. 3.13) dá `p_sat(T)` entre o ponto triplo (216,59 K) e o ponto crítico. Acima de `T_c` não há reserva líquida, e o código usa só gás ideal.
2. **Fase líquida.** Enquanto `p_ideal=mRT/V_c ≥ p_sat`, há líquido no cartucho. A evaporação mantém `p_sat` durante o disparo.
3. **Fase de vapor.** Sem líquido, o gás do cartucho se equaliza isotermicamente com o volume do disparo: `p=mRT/(V_c+V_s)`. A pressão cai em progressão geométrica a cada tiro.
4. **Regulador.** `p_d=min(p_disp, p_amb+p_reg)`. O disparo é recusado (`propellant_depleted`) quando `p_d−p_amb<p_min`.
5. **Bocal.** Bernoulli com perda: `v=C_d√(2Δp/ρ)`. Estende a [família 04](../04-velocidade-saida-pressao/README.md), que é o caso `C_d=1`.
6. **Consumo.** `m_gás=p_d V_s/(RT)`, em gás ideal, limitado à massa restante.
7. **Energia.** O trabalho hidráulico é `W=Δp·V_dose`, e a energia cinética da dose é `E_k=C_d² W`. A diferença `W−E_k` é perda no bocal. O recuo é o impulso `J=m_d v`, e a velocidade de recuo de um aparelho livre é `J/M`.

8. **Nuvem de descarga (0.10.0, só visual).** O gás de um disparo sai pela boca logo atrás da dose. Expandido ao ar, ele ocupa `V=m_gás R T/p_amb` e começa como uma esfera de raio `r₀=(3V/4π)^{1/3}`. A expansão isentrópica a partir do regulador esfria o gás para `T₂=T₁(p₂/p₁)^{(γ−1)/γ}`, bem abaixo do ponto de orvalho, e o ar úmido que ele arrasta condensa numa névoa branca. A névoa cresce como uma baforada turbulenta, `r=r₀(1+t/t₀)^{1/4}` com `t₀=12 ms`, e avança pelo eixo do cano. Sua espessura óptica cai com a diluição e a evaporação: `τ=2,5(r₀/r)²e^{−t/0,35 s}`. O crescimento em `t^{1/4}` é o de uma baforada de momento; as constantes `t₀`, 2,5 e 0,35 s são escolhas visuais.

## Hipóteses e limites

- **Cartucho isotérmico na temperatura ambiente.** Disparos rápidos esfriam o cartucho por evaporação e reduzem a pressão. Esse efeito não é calculado.
- **Gás ideal.** O CO₂ real a ~5,7 MPa tem fator de compressibilidade bem abaixo de 1. O cartucho real guarda mais massa no vapor do que o modelo prevê. A transição para a fase de vapor é, portanto, aproximada, e o número de cargas é uma estimativa conservadora.
- **Regulador ideal**, sem queda de pressão por vazão e sem histerese. O escoamento no bocal é estacionário: a aceleração da coluna de fluido e o atrito no cano não são integrados.
- **Recuo** para um aparelho livre, sem a mão ou o corpo absorvendo o impulso.

## Exemplo

Os valores são os do perfil [co2.toml](../../../config/handheld/co2.toml): `T=293,15 K`, `p_amb=101325 Pa`, `p_reg=1 MPa`, `C_d=0,95`, `ρ=1200 kg/m³`, dose de 15 ml (18 g), volume morto de 2 ml, cartucho de 12 g em 16 ml e aparelho de 1,2 kg.

- **Pressão de vapor:** `p_sat=5,7292 MPa`. A 0 °C, o mesmo cálculo dá 3,4850 MPa; as referências tabeladas são 5,7291 e 3,4851 MPa.
- **Reserva líquida:** existe enquanto `m ≥ p_sat V_c/(RT)=1,6551 g`. Com 12 g, o regulador limita: `p_d=1,101325 MPa`.
- **Velocidade:** `v=0,95·√(2·10⁶/1200)=38,7836 m/s`.
- **Energia:** `W=15 J` e `E_k=13,5375 J`, eficiência 90,25 %.
- **Consumo:** `m_gás=1101325·17·10⁻⁶/(188,924·293,15)=0,33806 g` por disparo.
- **Recuo:** `J=0,69810 N·s` e `v_r=0,58175 m/s`.
- **Autonomia:** o cartucho de 12 g dá **36 cargas** até `p_min=0,1 MPa`. O reservatório de 120 ml de fluido acaba antes, em 8 doses.
- **Nuvem de descarga:** `V=0,33806·10⁻³·188,9·293,15/101325=184,75 ml`, `r₀=3,5332 cm`. Na dose de 30 ml do perfil de CO₂ desde a 0.11.0 (0,63634 g de gás por disparo, 27,07 J, 20 cargas), `V=347,77 ml` e `r₀=4,3625 cm`. Com `γ=1,29`, a expansão isentrópica de 1,101325 MPa a 101325 Pa dá `T₂=171,45 K`.
- **Cartucho sem líquido:** com 0,5 g, a pressão equalizada é `0,5·10⁻³·188,924·293,15/33·10⁻⁶=0,83914 MPa`, abaixo do regulador. A velocidade cai para 33,3136 m/s.

## Código e testes

Código: [propulsion.rs](../../../crates/portal-core/src/propulsion.rs) (`co2_vapor_pressure_pa`, `co2_shot` e `plan_shot`), e o débito do gás em [Simulation](../../../crates/portal-core/src/simulation.rs), com o evento `propellant_used`. A nuvem: `co2_cloud` em [effects.rs](../../../crates/portal-desktop/src/effects.rs) e em [composite.wgsl](../../../crates/portal-desktop/src/composite.wgsl).

Testes em [handheld.rs](../../../crates/portal-core/tests/handheld.rs): pontos de saturação, Bernoulli com `C_d`, consumo, queda abaixo do regulador e recusa do cartucho vazio.
