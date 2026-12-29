# 32 — Restrições de densidade e viscosidade visual

**Categoria:** solver visual PBF adaptado. [MathML](equacoes.mml) · [visualizar](../index.xhtml#32-fluido-pbf).

`p` usa metros, `v` m/s, `Δt` segundos, `ρ` é a razão da pasta [31](../31-particulas-kernels/README.md), `λ` tem unidade de m² e `ν` é um coeficiente adimensional de mistura de velocidades.

```text
v* = v + Δt a(p,v,t); p* = p + Δt v*
C_i = max(ρ_i−1,0)
λ_i = −C_i / (Σ_k ||∇_k C_i||² + 0,01/h²)
s_corr = −0,0001 h² [W(d,h)/W(0,3h,h)]⁴
Δp_i = V_p Σ_j (λ_i+λ_j+s_corr) ∇W_ij + A_cohesion
||Δp_i|| ≤ 0,2 ℓ
v_i = (p_new−p_old)/Δt
v_XSPH,i = v_i + ν V_p Σ_j (v_j−v_i) W_ij
```

A estrutura de restrições de densidade, pressão artificial e XSPH vem de [Macklin e Müller, 2013](https://matthias-research.github.io/pages/publications/pbf_sig_preprint.pdf). Esta versão usa somente compressão positiva, regularização dimensionada por `h`, correções limitadas e coeficientes próprios. Não implementa confinamento de vorticidade.

Poly6 estima a densidade, enquanto Spiky aproxima o gradiente utilizado nas restrições. O denominador usa esse gradiente substituto; não é a diferenciação analítica exata da Poly6.

O termo artístico de coesão soma `−cohesion × d × (1−r/h)` para `ℓ<r<h`. Ele não é tensão superficial medida em N/m. `ν` também não é a viscosidade em Pa·s nem o parâmetro reológico `K` do núcleo. Quantidades de naturezas distintas não são convertidas automaticamente.

Cada iteração calcula todas as correções antes de atualizar posições, no formato Jacobi, e projeta contatos. Colisões usam a geometria conhecida da cena, com varredura do deslocamento e margem de raio; a resposta visual usa restituição de 0,03 e retenção tangencial de 0,96. São escolhas de animação, sem certificação de conservação de energia.

Os efeitos recebem todo tick do núcleo e dividem seu intervalo em subpassos de até `1/240 s`, o limite da API do solver (até a 0.9.1, `1/480 s`). As listas de vizinhas são montadas uma vez por subpasso e mantidas nas iterações, como em Macklin e Müller; antes eram refeitas a cada iteração. A busca usa uma tabela de hash espacial com ordenação por contagem e devolve as mesmas vizinhas na mesma ordem das listas por célula, o que é testado. Partículas que molham uma face seguem a [família 51](../51-pelicula-molhamento/README.md): a projeção as mantém no plano da face, e as assentadas ficam fora do cálculo de pressão. A aproximação visual de forças é semi-implícita, não o RK4 da predição calibrável. A emissão usa posições de nascimento integradas pela balística, depois evolui neste solver independente. A aceleração externa reutiliza gravidade/vento/arrasto do corpo efetivo; não recalibra arrasto individual de cada gota.

Exemplo de simetria: duas partículas opostas com velocidade comum de 0,3 m/s deslocam seu centro em `0,3/480=0,000625 m` em um passo de `1/480 s`, sem forças externas. Esse caso é testado junto de compressão, contatos, limites e independência da frequência de renderização em [liquid.rs tests](../../../crates/portal-render/tests/liquid.rs).

Expiração e descarte por orçamento retiram partículas visuais explicitamente e aparecem nas estatísticas. Só entre esses eventos a quantidade de partículas representa volume nominal constante. A contabilidade física de volume/energia continua exclusivamente no núcleo. Código: [solver e emissão](../../../crates/portal-render/src/liquid.rs).
