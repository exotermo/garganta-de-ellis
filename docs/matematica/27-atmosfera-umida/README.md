# 27 — Atmosfera e densidade do ar úmido

**Categoria:** mistura de gases ideais e aproximação empírica de pressão de saturação. [MathML](equacoes.mml) · [visualizar](../index.xhtml#27-atmosfera-umida).

| Símbolo | Significado e unidade |
|---|---|
| `t_C`, `T` | Temperatura ambiente em °C e K |
| `p`, `e_s`, `e` | Pressão total, saturação sobre água líquida e pressão parcial de vapor, Pa |
| `RH` | Umidade relativa sobre água líquida, fração de 0 a 1 |
| `R_d`, `R_v` | Constantes específicas aproximadas: 287,05 e 461,5 J/(kg·K) |
| `ρ` | Densidade do ar úmido, kg/m³ |

```text
T = t_C + 273,15
e_s = 611,2 exp(17,62 t_C / (243,12 + t_C))
e = RH e_s
ρ = (p − e)/(R_d T) + e/(R_v T)
```

A densidade resulta da soma das densidades dos componentes, usando suas pressões parciais na equação de estado ideal. O [NPL](https://www.npl.co.uk/resources/q-a/dew-point-and-relative-humidity) fornece a aproximação de Magnus usada para saturação e a definição de umidade relativa. As constantes específicas e a interpretação como gases ideais estão na [NASA POWER](https://power.larc.nasa.gov/docs/methodology/meteorology/relative-humidity/). A relação geral entre estado e densidade está na [NASA Glenn](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/equation-of-state/).

O domínio escolhido no projeto é `−40..60 °C`, `20000..110000 Pa`, `RH∈[0,1]` e `e<p`. A referência de RH permanece água líquida mesmo abaixo de zero; não se troca implicitamente para saturação sobre gelo no perfil de neve. A aproximação não implementa correções de gás real, CO₂ ou fator de aumento da pressão de vapor. A incerteza da fórmula de saturação não é a incerteza do modelo completo.

No modo `fixed`, o motor usa `earth.air_density_kg_m3`; temperatura/pressão/umidade continuam registradas e avaliadas pelo envelope, mas não alteram o arrasto. No modo `moist_ideal_gas`, a densidade calculada alimenta o arrasto da pasta [05](../05-arrasto/README.md). Não há lei térmica inferida para viscosidade/densidade do fluido.

Exemplo: ar seco a 0 °C e 101325 Pa dá `ρ≈1,29228367 kg/m³`; a 20 °C com RH=0,5 dá `e_s≈2332,596 Pa` e `ρ≈1,19888 kg/m³`. O ponto `t_C=0` fornece `e_s=611,2 Pa` diretamente. Os testes conferem esses limites, resposta à pressão/temperatura/umidade e mudança no tempo de impacto. Código: [environment.rs](../../../crates/portal-core/src/environment.rs), [ballistics.rs](../../../crates/portal-core/src/physics/ballistics.rs) e [testes](../../../crates/portal-core/tests/adverse.rs).
