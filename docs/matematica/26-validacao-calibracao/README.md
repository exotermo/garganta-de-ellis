# 26 — Volume, resíduos e identificabilidade

**Categoria:** estatística descritiva, avaliação numérica e diagnóstico local. [MathML estruturado](equacoes.mml) · [visualizar](../index.xhtml#26-validacao-calibracao).

## Equações e símbolos

| Símbolo | Significado e unidade |
|---|---|
| `V_s`, `V̄`, `s_V` | Volume observado, média dos disparos `fit` e desvio padrão amostral, em mL |
| `n` | Número de observações de volume em `fit`, pelo menos dois para ajustar a dose |
| `x_i`, `y_i`, `e_i` | Vetores de posição prevista, observada e erro, em metros |
| `N` | Número de posições no grupo avaliado (`fit` ou `validation`) |
| `ē`, `e_mean`, `e_max`, `RMSE_pos` | Vetor de viés, média das normas, máximo e raiz do erro quadrático médio espacial, em metros |
| `h`, `Δ_h` | Passo de integração em segundos e maior diferença espacial ao reduzir o passo, em metros |
| `J`, `K`, `λ_min`, `λ_max` | Jacobiano padronizado nas coordenadas normalizadas, `JᵀJ` e seus autovalores |
| `κ(J)`, `ρ_columns` | Condição espectral e correlação das colunas do Jacobiano, adimensionais |
| `N_val`, `RMSE_V,val` | Contagem de volumes de validação e erro contra a média de ajuste, em mL |

Representação textual:

```text
V̄ = Σ_s∈fit V_s / n
s_V² = Σ_s∈fit (V_s − V̄)² / (n − 1)
e_i = x_i − y_i
RMSE_pos = sqrt(Σ_i ||e_i||² / N)
ē = Σ_i e_i / N
e_mean = Σ_i ||e_i|| / N; e_max = max_i ||e_i||
Δ_h = max_i ||x_h,i − x_(h/2),i||
K = Jᵀ J
κ(J) = sqrt(λ_max / λ_min)
ρ_columns = K_12 / sqrt(K_11 K_22)
RMSE_V,val = sqrt(Σ_s∈validation (V_s − V̄)² / N_val)
```

As duas primeiras somas usam somente volumes de ajuste. A última usa somente volumes de validação, sem alterar `V̄`. As métricas espaciais são calculadas separadamente para os grupos de disparos completos. O RMSE usa **N posições**, não `3N` coordenadas; o objetivo padronizado da pasta [25](../25-ajuste-parametros/README.md) é outra grandeza.

## Derivação e implementação

A média minimiza a soma quadrática das diferenças de volume quando cada disparo tem o mesmo peso. O denominador `n−1` descreve a variância amostral; não representa erro padrão da média. Ao ajustar o volume, o modelo de esfera equivalente recalcula massa e área antes de ajustar velocidade/arrasto.

Acumular `||e||²` e dividir pela quantidade de posições produz o erro quadrático médio espacial. O viés mantém o sinal por eixo, enquanto a média das normas não permite cancelamento entre sinais. Erros de todas as observações permanecem no CSV.

O refinamento compara previsões com `h` e `h/2` nos mesmos tempos, sem reajustar os parâmetros. É um indicador de sensibilidade ao passo, não uma estimativa rigorosa do erro total ou do erro de modelo.

Para dois parâmetros, os autovalores de `K` indicam posto e condicionamento do Jacobiano local. O código calcula `λ_max=(a+d+hypot(a−d,2b))/2` e `λ_min=max(ad−b²,0)/λ_max`, com `K=[[a,b],[b,d]]`. Se não houver autovalor mínimo positivo suficiente, reporta condição ausente e rejeita identificabilidade. O valor mínimo precisa exceder `1e-16`, e a condição precisa ser ≤ `1e6`. Em um parâmetro exige norma quadrática da coluna > `1e-16` e reporta condição 1. Os limites são decisões do projeto e dependem da escala normalizada.

## Exemplo e verificação

Volumes `17,97; 18,01; 18,02; 18,00 mL` dão média `18,00 mL` e desvio amostral `sqrt(0,0014/3) ≈ 0,021602469 mL`. Dois volumes de validação `17,98` e `18,02 mL` dão RMSE `0,020 mL`.

Com erros vetoriais `(0,003; 0,004; 0)` e `(0; 0; 0,012) m`, as normas são `0,005` e `0,012 m`; o RMSE espacial é `sqrt((0,005²+0,012²)/2) ≈ 0,009192388 m`, a média das normas é `0,0085 m`, o máximo é `0,012 m` e o viés é `(0,0015; 0,002; 0,006) m`. Para `K=diag(4,1)`, `κ(J)=2`.

Os testes alteram observações e volumes de validação e exigem candidata idêntica; rejeitam ausência de volume independente, RMSE alto, ótimo nos limites e arrasto não identificável com densidade do ar zero. Código: [calibration/mod.rs](../../../crates/portal-core/src/calibration/mod.rs), [solver.rs](../../../crates/portal-core/src/calibration/solver.rs) e [tests.rs](../../../crates/portal-core/src/calibration/tests.rs).

## Limites e fontes

Condição finita não comprova identificabilidade global, realismo do modelo ou independência dos erros. Não invertemos `JᵀJ` para apresentar intervalos de confiança. Aprovação sintética valida o fluxo de software, sem calibrar o aparelho. Todos os critérios de aprovação estão no [manual](../../calibracao.md).

Fontes primárias: [NIST — análise e validação de calibração](https://www.itl.nist.gov/div898/handbook/mpc/section3/mpc365.htm) e [Ceres — Jacobiano, posto e covariância](https://ceres-solver.readthedocs.io/latest/nnls_covariance.html). Fórmulas descritivas, exemplos e critérios de aceitação foram explicitados para este projeto.
