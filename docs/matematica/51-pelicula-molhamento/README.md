# 51 — Película, molhamento e escurecimento da superfície

**Categoria:** modelo visual do fluido na superfície (0.10.0). Usa leis físicas conhecidas com a reologia não calibrada do núcleo. [MathML](equacoes.mml) · [visualizar](../index.xhtml#51-pelicula-molhamento).

> **Desde a 0.11.0**, os perfis do aparelho usam um gel com tensão de escoamento. A drenagem e a película desses perfis estão na [família 54](../54-pelicula-escoamento/README.md); a quebra do jato, o respingo e a mancha, na [família 53](../53-jato-respingo/README.md). As fórmulas desta família continuam valendo para `τ_y=0`, o padrão do `Config`. O exemplo abaixo é o perfil da 0.10.0.

O fluido é um gel que engrossa com a deformação, descrito pela lei de potência da [família 09](../09-reologia-lei-potencia/README.md): `K=0,8 Pa·sⁿ`, `n=1,6`, `ρ=1200 kg/m³`. Até a 0.9.1, a partícula que tocava a parede perdia a componente normal da velocidade e quicava; quase todo o líquido escorregava e caía no chão. Agora ela **molha** a face que toca e passa a escorrer como uma película fina.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `n` (vetor) | normal externa da face molhada | — |
| `c` | posição do plano da face: `n·x=c` | m |
| `r` | raio da partícula, `0,48 ℓ` | m |
| `ℓ` | espaçamento das partículas, `∛V_p` | m |
| `δ` | espessura da película, igual a `ℓ` | m |
| `K`, `n` | consistência e índice da lei de potência | Pa·sⁿ, — |
| `g_t` | gravidade projetada na face | m/s² |
| `u` | velocidade média de drenagem da película | m/s |
| `τ` | tempo de relaxação da velocidade tangencial | s |
| `μ`, `γ̇` | viscosidade aparente e taxa de cisalhamento | Pa·s, 1/s |
| `β` | fator de espalhamento `D_max/D` | — |
| `Re`, `We`, `Oh` | números de Reynolds, Weber e Ohnesorge | — |
| `σ` | tensão superficial, **suposta** igual à da água: 0,072 N/m | N/m |
| `a`, `a_w` | albedo da superfície seca e molhada | — |
| `r_e`, `r_i` | refletância difusa externa (0,06) e interna da película | — |

## Modelo

1. **Molhamento.** No contato com o chão, a parede-alvo ou um obstáculo, a partícula guarda a face. A componente normal da velocidade é absorvida, e a posição fica presa ao plano `n·p=c+r`. Ela só deixa a face ao passar da borda, e então cai livre (pinga da borda). Ao chegar ao chão, passa para uma película de chão. O tanque de demonstração (`fluid-demo`) mantém o contato antigo, para empoçar em volume.
2. **Drenagem.** Película de Nusselt para fluido de lei de potência: `u = n/(2n+1) · (ρ|g_t|/K)^{1/n} · δ^{(n+1)/n}`, na direção de `g_t`. No chão, `g_t=0` e não há drenagem.
3. **Relaxação.** A velocidade tangencial tende a `u` com decaimento exato, `v_t ← u+(v_t−u)e^{−Δt/τ}`, onde `τ=ρδ²/μ` e `μ=K γ̇^{n−1}`. A taxa de cisalhamento é `γ̇=max(|v_t−u|,|u|)/δ`.
4. **Espalhamento.** A pressão do PBF ([família 32](../32-fluido-pbf/README.md)) afasta as partículas no plano da face. Na película, a correção por iteração pode chegar a `0,5 ℓ` (no volume, `0,2 ℓ`).
5. **Assentamento.** A partícula molhada que está lenta em relação à drenagem (`|v−u|<0,02 m/s`) e sem compressão (`ρ_i≤1,02`) fica **assentada**. Ela só escorre com a drenagem e serve de fronteira fixa para o líquido que chega, sem entrar no cálculo de pressão. Uma vizinha comprimida a acorda.
6. **Escurecimento.** Uma superfície difusa coberta de líquido fica mais escura porque a luz refletida por dentro da película volta à superfície. Pelo modelo de Lekner e Dorf (1988), `a_w = a(1−r_e)(1−r_i)/(1−a r_i)` com `r_i=1−(1−r_e)/n²` e `n=1,333`. O compositor aplica essa fórmula por canal onde o fluido está a menos de 2 cm da superfície, exceto dentro da boca aberta, onde a abertura toma o lugar da parede.

As linhas de `β` e `Oh` não entram no código. Elas servem para conferir o resultado: a primeira estima o tamanho da mancha, e a segunda diz se o jato se quebra em gotas.

## Hipóteses e limites

- A reologia (`K`, `n`) é a do núcleo e não foi medida. A tensão superficial do gel é desconhecida; `σ=0,072 N/m` é uma suposição.
- A película tem uma partícula de espessura. Não há ângulo de contato, histerese de molhamento nem formação de filetes.
- O assentamento é uma aproximação de desempenho. Uma película assentada se comporta como gel imóvel sob pressão, o que é razoável para um fluido de alta viscosidade aparente, mas não é um modelo de tensão de escoamento.
- O escurecimento usa o brilho já iluminado da cena como albedo. É uma aproximação visual, não uma renderização radiométrica.

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): dose de 15 ml em 384 partículas e velocidade de saída de 38,78 m/s.

- **Espaçamento:** `ℓ=∛(15·10⁻⁶/384)=3,3930 mm`.
- **Drenagem numa parede vertical:** `u=(1,6/4,2)·(1200·9,80665/0,8)^{1/1,6}·0,0033930^{2,6/1,6}=1,4888 cm/s`.
- **Espalhamento da dose:** a esfera equivalente tem `D=30,598 mm`. Com `γ̇=v/D=1267,5 1/s`, `μ=58,192 Pa·s`, `Re=24,472` e `We=767083`, dá `P=213489` e `β=1,8905`, ou seja, `D_max=5,7845 cm`. A película simulada mede cerca de 5,3 cm.
- **O jato não se quebra:** o jato de `d=3,751 mm` tem `μ=205,02 Pa·s` e `Oh=360,13`. O comprimento de quebra de Weber, `L=12√We(1+3Oh)d`, passa de 14 km. Por isso o jato contínuo e fino visto em voo é coerente com o modelo.
- **Parede molhada:** `r_i=0,47099`. Uma parede de albedo `a=0,3` fica com `a_w=0,17373`, ou 57,9 % do brilho seco.

## Código e testes

Código: `Film`, `FilmFlow`, `on_face` e o assentamento em [liquid.rs](../../../crates/portal-render/src/liquid.rs); o escurecimento em [composite.wgsl](../../../crates/portal-desktop/src/composite.wgsl).

Testes em [liquid.rs](../../../crates/portal-render/tests/liquid.rs):

- velocidade de Nusselt e relaxação;
- o disparo do perfil de CO₂ molha a parede com as 384 partículas, num disco de 4 a 8 cm, assentado e escorrendo devagar.
