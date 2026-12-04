# 25 — Ajuste ponderado e robusto de parâmetros

**Categoria:** estimação numérica de parâmetros de um modelo efetivo. [MathML estruturado](equacoes.mml) · [visualizar](../index.xhtml#25-ajuste-parametros).

## Equações e símbolos

| Símbolo | Significado e unidade |
|---|---|
| `θ = (v₀, C_d)` | Velocidade global em m/s e coeficiente de arrasto adimensional; um deles pode ser mantido fixo |
| `L_j`, `U_j`, `q_j` | Limites físicos e parâmetro normalizado em `[0,1]` |
| `x_ik(θ)`, `y_ik` | Coordenada prevista e observada, em metros, da posição `i`, eixo `k` |
| `σ_i` | Escala positiva em metros, aplicada igualmente aos três eixos da posição |
| `r_ik`, `δ`, `Φ` | Resíduo padronizado, transição de Huber e objetivo, adimensionais |
| `J`, `W`, `H`, `g` | Derivadas em relação a `q`, pesos diagonais, sistema normal e gradiente aproximado |
| `D`, `λ`, `Δq` | Diagonal de amortecimento, fator positivo e incremento normalizado |

Representação textual:

```text
θ_j = L_j + (U_j − L_j) q_j
r_ik = (x_ik(θ) − y_ik) / σ_i
Φ_LS = ½ Σ_ik r_ik²
φ_δ(r) = r²/2                       para |r| ≤ δ
         δ (|r| − δ/2)              para |r| > δ
Φ_Huber = Σ_ik φ_δ(r_ik)
w_ik = 1                            para |r_ik| ≤ δ, incluindo zero
       δ/|r_ik|                     para |r_ik| > δ
H = Jᵀ W J; g = Jᵀ W r
D_jj = max(H_jj, 10⁻¹²); D_jk = 0 para j ≠ k
(H + λD) Δq = −g
q_next = clamp(q + Δq, 0, 1)
```

Somente posições de disparos `fit` entram nas somas e no Jacobiano. O volume médio é estimado antes deste ajuste pela pasta [26](../26-validacao-calibracao/README.md); depois permanece fixo na otimização.

## Derivação e procedimento

Dividir o erro por `σ_i` dá peso quadrático `1/σ_i²` a cada coordenada. Linearizar `r(q + Δq) ≈ r(q) + JΔq` e derivar o objetivo quadrático ponderado produz `HΔq = −g`. A diagonal positiva estabiliza o sistema de Levenberg–Marquardt. Para Huber, a derivada da perda dividida pelo resíduo fornece os pesos indicados; a fórmula abreviada `min(1,δ/|r|)` do MathML tem extensão `w(0)=1`.

O motor obtém `J` por diferenças de `1e-5` na coordenada normalizada, com intervalo truncado nos limites. A busca começa pela base projetada e uma grade de sete valores por parâmetro; o objetivo avaliado é o robusto completo, não apenas a aproximação quadrática. A atualização é aceita somente se o objetivo diminuir. Detalhes, critérios de parada e limites ficam no [manual de calibração](../../calibracao.md).

A perda é aplicada **por coordenada**, não à norma do vetor de três componentes. Rotacionar os eixos pode, portanto, alterar o ajuste robusto; a opção quadrática com escala isotrópica não tem essa diferença. A escolha deve permanecer registrada com o referencial.

## Hipóteses e limites

É um ajuste local de até dois parâmetros, sem garantia de mínimo global. `σ` representa uma escala fornecida; não estimamos covariância temporal, erro de pose, incerteza de tempo ou parâmetros reológicos. Não há intervalo de confiança automático. Huber reduz influência de erros extremos, sem demonstrar que uma observação seja inválida. Nenhuma observação é apagada.

## Exemplo e verificação

Uma previsão de `1,003 m`, observação de `1,000 m` e `σ=0,002 m` dão `r=1,5` e custo quadrático `1,125`. Para `r=3` e `δ=1,5`, Huber dá `3,375`, peso `0,5`, enquanto o custo quadrático é `4,5`.

No problema escalar `J=4`, `r=2`, `λ=0,001`, temos `H=16`, `g=8`, `D=16` e `Δq=−8/16,016 ≈ −0,4995004995`. A velocidade de `46 m/s` nos limites `[1,200]` corresponde a `q=45/199 ≈ 0,2261306533`.

Os testes Rust recuperam parâmetros sintéticos, conferem velocidade com queda livre analítica independente, comparam Huber com mínimos quadrados sob um erro extremo e verificam que alterar a validação não altera a candidata. Código: [solver.rs](../../../crates/portal-core/src/calibration/solver.rs) e [tests.rs](../../../crates/portal-core/src/calibration/tests.rs).

Fontes primárias: [NIST — regressão não linear](https://www.itl.nist.gov/div898/handbook/pmd/section1/pmd142.htm) e [Ceres — perdas robustas](https://ceres-solver.readthedocs.io/latest/nnls_modeling.html). Normalização, grade, amortecimento e tolerâncias são decisões próprias deste projeto, sem alegação de reproduzir o solver Ceres.
