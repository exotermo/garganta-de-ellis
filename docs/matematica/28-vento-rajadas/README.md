# 28 — Vento variável e tempo de integração

**Categoria:** campo de vento prescrito, determinístico, e integração numérica. [MathML](equacoes.mml) · [visualizar](../index.xhtml#28-vento-rajadas).

| Símbolo | Significado e unidade |
|---|---|
| `w_mean`, `A`, `w(t)`, `v`, `u` | Vetores de vento médio, amplitude, vento instantâneo, velocidade do projétil e velocidade relativa, m/s |
| `P`, `t`, `h` | Período da rajada, tempo simulado absoluto e passo, s |
| `φ`, `ω` | Fase em radianos e frequência angular, rad/s |

```text
ω = 2π/P
w(t) = w_mean + A sin(ωt + φ)
u = v − w(t)
||w(t)|| ≤ ||w_mean|| + ||A||
h ≤ P/32                         quando A ≠ 0
tempos dos estágios RK4 = t, t+h/2, t+h/2, t+h
```

A onda senoidal é uma escolha de ensaio, não um modelo meteorológico validado. As três componentes da amplitude têm a mesma fase. `earth.wind_m_s` é a velocidade para onde o ar se move no referencial local; não é uma direção meteorológica de origem. O arrasto usa a velocidade relativa da pasta [05](../05-arrasto/README.md). A desigualdade triangular dá um limite conservador para o envelope; ele pode exceder o máximo efetivo quando média e amplitude têm direções distintas.

O RK4 acoplado da pasta [06](../06-balistica-rk4/README.md) avalia esse vento no tempo de **cada estágio**. A regra de 32 passos por período é uma escolha numérica do projeto, acompanhada de testes de convergência; não garante precisão em qualquer regime. A guarda de arrasto também inclui a amplitude no limite de velocidade relativa. O período configurável fica entre 0,05 e 3600 s.

Exemplo: média zero, `A=(8,0,0) m/s`, `P=2 s`, `φ=0` dão vento `+8 m/s` em X no instante 0,5 s e `−8 m/s` em 1,5 s. Com o passo padrão `h=1/240 s`, um período de 2 s possui 480 passos. Para `P=0,05 s`, esse passo é recusado quando a amplitude não é zero.

Predição, simulação, contatos e calibração usam a mesma origem temporal. Com rajadas, os dados de calibração precisam de `launch_time_s` por disparo; `time_s` de cada posição continua relativo à saída do bico. Alterar a fase de lançamento muda a trajetória; o teste também confere convergência por refinamento e concordância entre predição e impacto simulado. Código: [ballistics.rs](../../../crates/portal-core/src/physics/ballistics.rs), [calibração](../../../crates/portal-core/src/calibration/data.rs) e [testes](../../../crates/portal-core/tests/adverse.rs).
