# 31 — Partículas, vizinhança e densidade

**Categoria:** discretização visual por partículas e kernels SPH. [MathML](equacoes.mml) · [visualizar](../index.xhtml#31-particulas-kernels).

| Símbolo | Unidade e significado |
|---|---|
| `V_p`, `ℓ`, `h` | Volume nominal da partícula, m³; espaçamento e raio de suporte, m |
| `p_i`, `d`, `r` | Posição, diferença de posições em metros e seu módulo |
| `W`, `∇W` | Kernel Poly6 em m⁻³ e gradiente Spiky em m⁻⁴ |
| `ρ_i` | Razão estimada entre densidade local e densidade de repouso, adimensional |

```text
ℓ = V_p^(1/3); h = 2,1 ℓ
W(r,h) = 315/(64πh⁹) (h²−r²)³          para 0 ≤ r < h
∇W(d,h) = −45/(πh⁶) (h−r)² d/r        para 0 < r < h
ρ_i = V_p Σ_j W(p_i−p_j,h)
```

Fora do suporte, ambos são zero; o gradiente também é zero no centro. A soma inclui a própria partícula para densidade. O fator `V_p` torna `ρ_i` adimensional. Referência dos kernels: [Müller, Charypar e Gross, 2003](https://matthias-research.github.io/pages/publications/sca03.pdf).

A implementação procura vizinhos nas 27 células em torno de cada partícula, com célula de lado `h`. A ordem das células e dos índices é fixa; não usamos a ordem de iteração do mapa hash. A vizinhança é reconstruída em cada iteração de densidade, uma escolha de custo/robustez desta implementação.

No dispositivo, `V_p = shot_ml × 10⁻⁶ / particles_per_shot`. Para 15 mL e 256 partículas, `V_p=5,859375×10⁻⁸ m³`. No teste de bancada, `ℓ=0,018 m` e 512 partículas representam `2,985984 L` nominais: esse teste não representa uma dose do dispositivo.

A emissão nominal também está no MathML: `t_birth,k=t_shot+(k+0,5)τ/N`, com duração visual `τ`, e `r_nozzle=sqrt(V_shot/(πv₀τ))`. `V_shot` usa m³, `v₀` m/s e `τ` segundos. Trata-se de uma distribuição de volume ao longo do tempo, sem resolver a hidráulica do bico.

Esses volumes são pesos discretos, não esferas rígidas medindo a forma real do jato. A densidade na superfície livre é subestimada por vizinhos ausentes; não há partículas de fronteira corrigindo o kernel junto à parede. Código: [liquid.rs](../../../crates/portal-render/src/liquid.rs). Os testes conferem redução de compressão, estado finito e preservação de partículas ativas sem expiração; não demonstram convergência para o fluido real.
