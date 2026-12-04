# 50 — Tecido do espaço-tempo: campo fraco e garganta de Ellis

[MathML](equacoes.mml) · [Visualização](../index.xhtml#50-tecido-espaco-tempo) · [Manual da página](../../tecido-espaco-tempo.md)

A página do tecido do espaço-tempo mostra três camadas calculadas no núcleo a partir do estado da simulação:

- a **Terra**, a fonte que domina tudo na cena (seção própria, desde a 0.9.1);
- o **campo fraco** das massas da cena, na relatividade geral linearizada de Einstein;
- a **garganta de Ellis** de cada boca aberta. Aqui as equações de Einstein são usadas ao contrário: a geometria escolhida diz qual matéria seria necessária para sustentá-la.

São consultas puras. Nada disso altera a simulação, e nada disso prevê que o portal possa existir.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `G`, `c` | constante gravitacional (6,67430×10⁻¹¹) e velocidade da luz | m³ kg⁻¹ s⁻², m/s |
| `Φ` | potencial gravitacional newtoniano | J/kg = m²/s² |
| `m`, `E`, `M` | massa de repouso, energia fictícia carregada e massa ativa `M=m+E/c²` | kg, J, kg |
| `R` | raio da esfera uniforme que representa o corpo | m |
| `r_s`, `α` | raio de Schwarzschild e desvio de um raio de luz rasante | m, rad |
| `g`, `h`, `v` | gravidade da Terra, altura sobre o chão e velocidade | m/s², m, m/s |
| `ℓ`, `r`, `b` | distância própria, raio areal e raio da garganta | m |
| `b₀`, `A` | `render.throat_radius_m` e fração de abertura do portal | m, — |
| `ρc²`, `p_r`, `p_t` | densidade de energia, pressão radial e tangencial | J/m³, Pa |
| `E*` | escala dimensional `b c⁴/G` da [família 18](../18-escala-energia-teorica/README.md) | J |

## A Terra (0.9.1)

A 0.9.0 deixava o planeta só como números soltos no painel. O mapa ignorava a maior fonte da cena, e as bocas eram tratadas como se estivessem num espaço vazio. A 0.9.1 corrige isso.

**Modelo.** A Terra é uma esfera uniforme de massa `M_T` e raio `R_T`, com centro em `(0, −R_T, 0)` no referencial local (leste, cima, norte). É o mesmo centro que a balística usa no modelo `gravity_model="central"`. Assim, `Φ_T(p)=−GM_T/‖p+R_T ŷ‖`.

**Por que a dose cai.** No limite de campo fraco e baixa velocidade, a geodésica da métrica com `g₀₀=−(1+2Φ/c²)` dá `d²x/dt²=−∇Φ`. A queda da dose é a deformação do **tempo** pela Terra, e a balística do simulador já integra esse termo. O que fica de fora são as correções pós-newtonianas. No calibre harmônico, a aceleração de uma partícula lenta é

`−(GM/r²)[1−4GM/(rc²)+v²/c²]+…`

e o termo relativo `ε_PN=4GM_T/(R_T c²)+v²/c²` aplicado à queda `gt²/2` dá a ordem de grandeza do erro. Esse número depende das coordenadas: é uma escala, não um desvio mensurável isolado. A luz no caminho do telêmetro cai `gL²/c²`, o dobro de uma partícula lenta com a mesma velocidade.

**Diferença estável.** O mapa e as bocas precisam de diferenças de `Φ_T` de 10⁻⁴ J/kg entre valores de ~6×10⁷ J/kg. Subtrair os dois valores perde ~10⁻⁴ de precisão relativa em f64. O código usa

`ΔΦ_T=GM_T(r_p²−r_q²)/(r_p r_q (r_p+r_q))`, com `r_p²−r_q²=‖p‖²−‖q‖²+2R_T(p_y−q_y)`,

em que `R_T²` se cancela exatamente. O teste confere 10 m ao longo do chão contra `GM_T d²/(2R_T³)` com erro relativo de 10⁻¹¹.

**Rotação.** O chão gira com a Terra. No referencial que gira, isso soma o potencial centrífugo `Φ_rot=−½ω²ρ²`, onde `ρ` é a distância ao eixo, com `ω=7,292115×10⁻⁵ rad/s` e o eixo na direção `(0, sin φ, cos φ)` para a latitude `φ` de `network.origin`. Os relógios em relação a um relógio distante usam `(Φ_T+Φ_rot+Φ_o)/c²−v²/(2c²)`, com `v` medido em relação ao chão.

**Mapa.** A camada azul é `(Φ_T(x, chão, z)−Φ_T(centro do mapa))/c²`. O chão plano se afasta da esfera longe da origem, então o potencial sobe nas bordas e forma uma bacia com fundo sob a origem. A profundidade desenhada é linear e só ilustrativa.

**Bocas no poço da Terra.** Cada boca está num ponto do potencial da Terra. Quem atravessa muda de potencial sem percorrer o caminho, então o portal teria de absorver ou fornecer `m·ΔΦ_bocas`. Os relógios das bocas também se afastam à taxa `ΔΦ_bocas/c²`. Frolov e Novikov (1990) mostraram que essa deriva pode transformar um wormhole numa máquina do tempo.

O simulador transporta o corpo de forma rígida e ainda não contabiliza essa energia. A página só a calcula.

## Campo fraco (massas da cena)

Longe de buracos negros e com velocidades pequenas, a métrica de Einstein fica perto da plana. Basta um potencial `Φ` (primeira linha da MathML):

- `g₀₀=−(1+2Φ/c²)` faz relógios mais fundos no poço andarem mais devagar;
- `gᵢⱼ=(1−2Φ/c²)δᵢⱼ` curva o espaço na mesma medida, e por isso a luz desvia o dobro do que Newton daria.

Cada fonte é uma esfera uniforme de massa `M=m+E/c²`. A energia fictícia do campo pesa como qualquer energia, pela equivalência massa-energia.

As fontes são:

| Fonte | Massa | Raio | Energia `E` |
|---|---|---|---|
| Corpo (avatar) | `player.mass_kg` | `player.radius_m` | — |
| Arma | `propulsion.device_mass_kg` + fluido + CO₂ | 0,12 m | energia do capacitor (`energy_j`) |
| Dose em voo | dose de fluido | esfera do volume da dose | energia depositada no campo (`field_ledger.stored_j`) |
| Campo na abertura | — | raio médio da elipse aberta | a mesma energia depositada, depois do impacto e até a liberação |

O mapa é um corte horizontal na altura de cada fonte. O potencial de uma esfera uniforme é `−GM/r` fora dela e `−GM(3R²−r²)/(2R³)` dentro, contínuo na superfície. Não há a singularidade de uma massa pontual.

Grandezas mostradas para cada fonte:

- **Raio de Schwarzschild** `r_s=2GM/c²`: o tamanho que a massa teria como buraco negro.
- **Desvio da luz** `α=4GM/(c²b)` para um raio que passa rente à esfera (`b=R`).
- **Ritmo do relógio** comparado a um relógio parado no chão: `dτ/dt−1 ≈ gh/c² + Φ_o/c² − v²/(2c²)`. O primeiro termo é a Terra, o segundo são as outras fontes e o terceiro é a dilatação do movimento (relatividade especial).

## Garganta de Ellis (hipotética)

A métrica é a da [família 14](../14-metrica-ellis/README.md), a mesma usada para a óptica do interior do portal. Na página, o raio da garganta cresce com a abertura: `b=b₀√A`.

Para `ds²=−c²dt²+dℓ²+r(ℓ)²dΩ²` com `r²=ℓ²+b²`, o tensor de Einstein dá:

- `r'=ℓ/r`;
- `r''=b²/r³`;
- `G_tt=(1−r'²−2rr'')/r²=−b²/r⁴`;
- `G_ℓℓ=(r'²−1)/r²=−b²/r⁴`;
- `G_θ̂θ̂=r''/r=b²/r⁴`.

Com `G_μν=8πG T_μν/c⁴`, isso dá:

- `ρc²=−c⁴b²/(8πG r⁴)`: a **densidade de energia é negativa**;
- `p_r=ρc²`: uma tração;
- `p_t=−ρc²`;
- `ρc²+p_r=2ρc²<0`: a **condição de energia nula é violada**. Nenhuma matéria conhecida faz isso em escala macroscópica.

A integral da densidade sobre o volume próprio dos dois lados é

`E=∫ρc² 4πr² dℓ=−(c⁴b²/2G)∫dℓ/(ℓ²+b²)=−πc⁴b/(2G)=−(π/2)E*`.

A massa ADM do Ellis é zero, porque a geometria é simétrica e sem massa vista de longe. `E` é a medida da quantidade de "matéria exótica" envolvida, não a massa vista de longe.

**Diagrama de imersão.** A fatia equatorial (`t` constante, `θ=π/2`) é desenhada como uma superfície no espaço plano 3D. Igualando `dℓ²+r²dφ²=dr²+dz²+r²dφ²`, vem `dz/dr=b/√(r²−b²)` e `z=b·arccosh(r/b)`.

Essa altura cresce sem limite, devagar, como um logaritmo. Por isso a página mede a profundidade a partir do anel `r=4b` e desenha o funil em metros reais.

As duas bocas são o mesmo funil visto dos dois lados. O tubo tracejado entre elas só indica essa ligação; ele não tem escala.

## O que a página exagera

- **Camada do campo fraco:** `Φ/c²` vale ~10⁻²⁵. A profundidade desenhada é `log₁₀|Φ/c²|` na faixa de 1,5 década abaixo do poço mais forte. É só ilustrativa, e os valores reais ficam no painel.
- **Zoom do disparo:** é um quadrado de 1 m com o campo só da dose em voo (ou da arma carregada, antes do tiro), em profundidade linear normalizada pelo ponto mais fundo. No mapa combinado, esse poço fica escondido sob o do corpo, que é centenas de vezes mais fundo.
- **Funis de Ellis:** são desenhados em escala real, sem exagero.

## Hipóteses e limites

- **Linearização.** Vale para `|Φ|/c²≪1` e `v≪c`. Aqui `|Φ|/c²` fica perto de 10⁻²⁵ e `v/c` perto de 10⁻⁷. Não há ondas gravitacionais, efeito gravitomagnético nem retardo de propagação: o campo é atualizado instantaneamente a cada estado.
- **Fontes.** Corpos são esferas uniformes. O corte horizontal ignora a diferença de altura entre fontes, e paredes e chão não têm massa.
- **Terra.** É uma esfera uniforme, sem achatamento, marés da Lua e do Sol ou o interior real (PREM). O centro de 1,5×`Φ_superfície` é o valor da esfera uniforme; a Terra real é mais concentrada. Os relógios contra o chão usam o `g` da configuração, e os relógios contra o infinito usam `GM_T/R_T`. Os destinos WGS84 vêm do elipsoide, mas o potencial usa a esfera; a diferença afeta só termos de ordem `d²/R`.
- **Garganta.** Ellis estático e esfericamente simétrico, sem a elipse, a parede ou a formação. A densidade negativa não está na simulação; é o que a geometria exigiria. O campo fictício do projeto é positivo e ~10³⁸ vezes menor que `|E|`.
- **Interação entre camadas.** A garganta e o campo fraco não são uma solução conjunta. São duas leituras separadas do mesmo estado.

## Exemplos

Os valores são do perfil `config/network/traversal.toml`, com `G=6,67430×10⁻¹¹` e `c=299792458 m/s`.

- **Corpo de 75 kg, `R=0,22 m`:**
  - `r_s=2GM/c²=1,11392×10⁻²⁵ m`;
  - `Φ/c²` na superfície `=−2,53165×10⁻²⁵`.
- **Dose de 15 ml a 1200 kg/m³ (18 g)**, com 1,61595 MJ fictícios:
  - `E/c²=1,79799×10⁻¹¹ kg`;
  - `R=(3V/4π)^(1/3)=0,0152992 m`;
  - `Φ/c²` na superfície `=−8,73714×10⁻²⁸`, cerca de 290 vezes mais raso que o corpo;
  - a 39,57 m/s, `−v²/(2c²)=−8,71085×10⁻¹⁵`, que domina o ritmo do relógio da dose.
- **Terra** (`M_T=5,9722×10²⁴ kg`, `R_T=6,371×10⁶ m`, `g=9,80665 m/s²`):
  - `Φ_T/c²=−6,96131×10⁻¹⁰`;
  - `g/c²=1,09114×10⁻¹⁶ m⁻¹`;
  - olhos a 1,62 m contra os pés: `1,76764×10⁻¹⁶`, ou 5,58 ns por ano.
  - Relógios ópticos já medem diferenças de altura de centímetros (Chou et al., 2010; Bothwell et al., 2022).
- **Garganta aberta, `b=0,95 m`:**
  - `ρc²=−5,33568×10⁴² J/m³`, e as pressões têm o mesmo módulo em Pa. Para comparar, o núcleo de uma estrela de nêutrons está perto de 10³⁴ Pa;
  - `E=−1,80601×10⁴⁴ J`, e `|E|/c²=2,00946×10²⁷ kg`, ≈1,06 massa de Júpiter;
  - profundidade do funil `b·arccosh 4=1,96027 m`;
  - o campo fictício de 1,61595 MJ é `8,94763×10⁻³⁹` de `|E|`.
- **Inclinação do funil:** em `r=2b`, `dz/dr=1/√3`.
- **Terra** (`M_T=5,9722×10²⁴ kg`, `R_T=6,371×10⁶ m`):
  - `r_s=2GM_T/c²=8,870 mm`;
  - `Φ_T/c²=−6,96131×10⁻¹⁰` na superfície, `−1,04420×10⁻⁹` no centro (esfera uniforme), `−6,54234×10⁻¹⁰` na órbita da ISS (408 km) e `−1,66982×10⁻¹⁰` no GPS (26 560 km).
- **Rotação no equador:** `Φ_rot/c²=−½(ωR_T)²/c²=−1,20075×10⁻¹²`. Um relógio na cena contra um relógio distante: `−6,97332×10⁻¹⁰`, ou −22,006 ms por ano (cerca de 60 µs por dia, o efeito que o GPS corrige).
- **Curvatura no chão:** 10 m ao longo do chão sobem `GM_T·100/(2R_T³c²)=8,57523×10⁻²²`. No mapa de 35,5 m do perfil de travessia, a variação é `1,22487×10⁻²⁰`, cerca de 48 000 vezes o poço do corpo.
- **Disparo de 4 m a 40 m/s:**
  - queda newtoniana `gt²/2=4,903 cm` (`t=0,1 s`);
  - `ε_PN=2,78454×10⁻⁹`, ou `1,36535×10⁻¹⁰ m` na queda;
  - a luz do telêmetro (`L≈4,005 m`) cai `1,75018×10⁻¹⁵ m`.
- **Bocas de ALPHA** (mesma altura, entrada em `z=4` e saída em `z=20`): `ΔΦ/c²=3,29289×10⁻²¹`, deriva de `2,84505×10⁻¹⁶ s` por dia, `0,0221962 J` para o corpo de 75 kg e `5,32710×10⁻⁶ J` para a dose.

## Código e testes

- Código: [spacetime.rs](../../../crates/portal-core/src/spacetime.rs), com `view`, `sphere_potential`, `ellis_energy_density`, `ellis_proper_energy`, `embedding_height` e `map_bounds`.
- Página: [spacetime.html](../../../crates/portal-render/src/spacetime.html) e [spacetime_page.rs](../../../crates/portal-render/src/spacetime_page.rs).
- Servidor ao vivo: [spacetime_web.rs](../../../crates/portal-desktop/src/spacetime_web.rs).

Testes em [spacetime.rs](../../../crates/portal-core/tests/spacetime.rs):
- continuidade do potencial da esfera;
- integral numérica da energia da garganta contra a fórmula fechada (10⁻⁹);
- `ρc²+p_r<0`;
- embedding e sua inclinação;
- poços do corpo e da arma em repouso;
- massa, energia e dilatação da dose em voo, e o zoom do disparo;
- as duas gargantas do par estável e a fração do orçamento fictício;
- mapa fixo pela configuração;
- Terra: limite newtoniano (+1 m = `GM/R²`), curvatura do chão com a diferença estável, rotação no equador e no polo;
- Terra na página: relógio da cena contra o infinito (~−22 ms/ano), curvatura do mapa ≫ poço do corpo, fundo da bacia sob a origem, correção pós-newtoniana e queda da luz, perfil contínuo;
- `ΔΦ` entre as bocas de ALPHA contra `GM_T(z_s²−z_e²)/(2R_T³)`.

## Fontes

- A. Einstein, "Die Feldgleichungen der Gravitation" (1915), e "Die Grundlage der allgemeinen Relativitätstheorie" (1916): equações de campo e limite newtoniano.
- H. G. Ellis, "Ether flow through a drainhole" (J. Math. Phys. 14, 104, 1973); M. S. Morris e K. S. Thorne, "Wormholes in spacetime and their use for interstellar travel" (Am. J. Phys. 56, 395, 1988): garganta, embedding e condição de energia.
- V. P. Frolov e I. D. Novikov, "Physical effects in wormholes and time machines" (Phys. Rev. D 42, 1057, 1990): deriva de relógios entre bocas em potenciais gravitacionais diferentes.
- N. Ashby, "Relativity in the Global Positioning System" (Living Rev. Relativ. 6, 1, 2003): potencial da Terra, rotação e relógios.
- C. W. Chou et al., "Optical clocks and relativity" (Science 329, 1630, 2010); T. Bothwell et al. (Nature 602, 420, 2022): dilatação gravitacional medida em laboratório.
- [NIST/CODATA: constantes](https://physics.nist.gov/cuu/Constants/Table/allascii.txt).
