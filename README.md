# Garganta de Ellis

**Um simulador de portais em Rust, explicado como um livro**

[![CI](https://github.com/exotermo/garganta-de-ellis/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/exotermo/garganta-de-ellis/actions/workflows/ci.yml)
[![Licença: MIT OR Apache-2.0](https://img.shields.io/badge/licen%C3%A7a-MIT%20OR%20Apache--2.0-blue)](#apêndice-d--licença)
![Versão 0.12.0](https://img.shields.io/badge/vers%C3%A3o-0.12.0-informational)
![Rust 1.99.1](https://img.shields.io/badge/rust-1.99.1-orange)

![Ida e volta em primeira pessoa pelo par de portais](docs/imagens/travessia-portais.gif)

---

## Sumário

- [Prefácio](#prefácio)
- **Parte I — Uso**
  - [Capítulo 1 — Instalação](#capítulo-1--instalação)
  - [Capítulo 2 — Primeiros passos na janela](#capítulo-2--primeiros-passos-na-janela)
  - [Capítulo 3 — O aparelho na mão e a arma 3D](#capítulo-3--o-aparelho-na-mão-e-a-arma-3d)
  - [Capítulo 4 — A página do tecido do espaço-tempo](#capítulo-4--a-página-do-tecido-do-espaço-tempo)
  - [Capítulo 5 — A linha de comando](#capítulo-5--a-linha-de-comando)
- **Parte II — Engenharia**
  - [Capítulo 6 — Arquitetura](#capítulo-6--arquitetura)
  - [Capítulo 7 — Configuração e perfis](#capítulo-7--configuração-e-perfis)
- **Parte III — A matemática**
  - [Capítulo 8 — As 58 famílias de equações](#capítulo-8--as-58-famílias-de-equações)
- **Parte IV — História**
  - [Capítulo 9 — Decisões de projeto](#capítulo-9--decisões-de-projeto)
  - [Capítulo 10 — Linha do tempo das versões](#capítulo-10--linha-do-tempo-das-versões)
  - [Capítulo 11 — Complicações e superações](#capítulo-11--complicações-e-superações)
- **Parte V — Qualidade e colaboração**
  - [Capítulo 12 — Testes e integração contínua](#capítulo-12--testes-e-integração-contínua)
  - [Capítulo 13 — Como contribuir](#capítulo-13--como-contribuir)
- **Apêndices**
  - [A — Glossário](#apêndice-a--glossário)
  - [B — Constantes e unidades](#apêndice-b--constantes-e-unidades)
  - [C — Referências](#apêndice-c--referências)
  - [D — Licença](#apêndice-d--licença)
  - [E — Mapa das pastas](#apêndice-e--mapa-das-pastas)

---

## Prefácio

*Garganta de Ellis* é um motor de simulação, escrito em **Rust**, de um dispositivo portátil que dispara uma dose de fluido contra uma parede e abre ali um portal. A garganta do portal é descrita pela **métrica de Ellis**, uma solução das equações de Einstein para um "buraco de minhoca" atravessável. Os pacotes internos se chamam `portal-*`, nome do projeto antes da publicação.

O projeto junta três camadas de natureza diferente, e este livro sempre diz em qual delas está cada coisa:

| Camada | Exemplos | Status |
|---|---|---|
| **Física real** | Gravidade, arrasto, balística RK4, atmosfera úmida, CO₂ saturado, relógios na gravidade da Terra, campo fraco de Einstein | Modelos conhecidos, simplificados. Os parâmetros não foram medidos no aparelho |
| **Relatividade hipotética** | Métrica de Ellis, geodésicas da luz pela garganta, energia exigida pela garganta | A matemática é real. Que tal garganta exista ou possa ser construída **não** é |
| **Regras de projeto e efeitos** | Reator fictício, orçamento do campo, fenda visual, distorção, ondas do portal | Escolhas de design, não previsões |

> **Aviso honesto.** Nada aqui prevê que um portal possa ser criado. O capítulo 8 mostra que uma garganta de 0,95 m exigiria energia **negativa** da ordem de −1,8×10⁴⁴ J (cerca de uma massa de Júpiter). O campo do projeto tem megajoules: ~10⁻³⁹ disso.

**Para quem é este livro.** Para quem quer rodar o simulador (Parte I), entender como ele foi construído (Parte II), estudar física e matemática pelas fórmulas implementadas (Parte III) ou conhecer as decisões e os tropeços do desenvolvimento (Parte IV).

**Como ler.** Os capítulos são curtos e levam aos manuais detalhados em [`docs/`](docs/README.md). Cada equação citada tem uma pasta própria em [`docs/matematica/`](docs/matematica/README.md), com símbolos, unidades, hipóteses, exemplo numérico e o arquivo do código que a implementa. As mesmas equações podem ser lidas no [visualizador MathML](docs/matematica/index.xhtml), aberto no navegador.

---

# Parte I — Uso

## Capítulo 1 — Instalação

O projeto fixa o **Rust 1.99.1** em [`rust-toolchain.toml`](rust-toolchain.toml), e as dependências ficam travadas em [`Cargo.lock`](Cargo.lock). Ele foi construído e testado em Fedora x86_64; outras plataformas não foram homologadas.

### Linux

```bash
git clone git@github.com:exotermo/garganta-de-ellis.git
cd garganta-de-ellis
bash scripts/bootstrap-rust.sh     # opcional: instala o Rust dentro de .tools/, sem mexer no PATH global
bash scripts/run.sh check          # valida a configuração e mostra as hipóteses
bash scripts/run.sh desktop        # abre a janela
```

Os scripts usam o Rust de `.tools/` quando ele existe, ou o do sistema. A primeira compilação baixa as dependências. Depois disso, `bash scripts/check.sh --offline` funciona sem rede.

O som da janela usa **cpal** (ALSA no Linux). Para compilar, o sistema precisa dos cabeçalhos do ALSA: `sudo dnf install alsa-lib-devel` (Fedora) ou `sudo apt install libasound2-dev` (Debian/Ubuntu). Sem dispositivo de saída (por exemplo, numa sessão RDP sem áudio), a janela avisa e segue em silêncio.

A janela usa **winit + wgpu**, com Vulkan ou GLES. Os efeitos precisam de alvos `RGBA32Float` renderizáveis. Se o driver recusar, use `--backend vulkan` ou o renderizador de referência na CPU, `--cpu-renderer`.

### Windows

O guia [docs/TRANSFERENCIA.md](docs/TRANSFERENCIA.md) mostra como usar o Cargo direto no Windows nativo. O caminho não foi homologado.

### Conferir a instalação

```bash
bash scripts/check.sh                              # formatação, Clippy e 123 testes
bash scripts/run.sh desktop --list-adapters        # adaptadores gráficos encontrados
bash scripts/run.sh desktop --gpu-probe --backend vulkan --fallback   # teste fora da tela
```

## Capítulo 2 — Primeiros passos na janela

Há três modos de controle, e eles não se combinam.

**Teclado, em primeira pessoa:**

```bash
bash scripts/run.sh desktop --config config/network/traversal.toml --backend vulkan
```

| Tecla | Ação |
|---|---|
| Enter ou Espaço | Carregar e disparar (sem personagem, Espaço dispara) |
| W A S D | Caminhar |
| Shift / Ctrl / Espaço | Correr / agachar / pular |
| Setas ou botão direito | Olhar (o botão direito captura o mouse) |
| Tab | Próximo destino, com o aparelho livre |
| C | Cancelar a carga ou o voo, ou fechar o portal |
| P / R | Pausar / reiniciar |
| = / − | Tempo 10× / câmera lenta 0,1×. O passo físico não muda |
| F | Alternar HUD, cena e normais das partículas |
| H / I | Cópia da tela do aparelho / câmera de inspeção da arma |
| F12 ou S | Salvar captura em PNG |
| Esc | Soltar o mouse; com o mouse livre, fechar |

**Mouse, pensado para desktop e RDP** ([manual](docs/controles-mouse.md)): segure o esquerdo para caminhar, arraste com o direito para olhar, use a roda para dar passos e o clique da roda para disparar. O cursor nunca é capturado.

```bash
bash scripts/run.sh desktop --config config/network/traversal.toml --mouse-controls --backend vulkan
```

**Toque, para celular via RDP** ([manual](docs/controles-mobile.md)), com botões grandes na tela: DISPARAR, FRENTE, PARAR, GIRA ESQ/DIR e outros.

```bash
bash scripts/run.sh desktop --config config/network/mobile.toml --touch-controls --backend vulkan
```

**O ciclo do aparelho.** Os estados seguem esta ordem:

```text
IDLE → CHARGING → FIRING → IN_FLIGHT → OPENING → STABLE → COLLAPSING → IDLE
```

O reator fictício carrega a energia, a dose de 15 mL voa a ~40 m/s e o impacto abre o portal. Em `STABLE` dá para atravessar, até o dreno de energia fechar a abertura. Cada boca é **unilateral**: a frente mostra o destino e deixa passar, e o verso é parede comum ([detalhes](docs/movimentacao-e-travessia.md)).

**Outros perfis visuais:**

| Perfil | O que mostra |
|---|---|
| `config/visual/gpu-portal.toml` | Carga, jato e crescimento do portal na GPU |
| `config/visual/rift.toml` | A abertura em fenda e a distorção ao redor ([manual](docs/fenda-espaco-tempo.md)) |
| `config/visual/liquid.toml` (com `--fluid-view --time-scale 0.1`) | O fluido de perto, em câmera lenta ([manual](docs/renderizacao-fluidos.md)) |
| `config/network/demo.toml` | Destinos WGS84 e o par de bocas conectado ([manual](docs/navegacao-e-portais.md)) |

![Carga, jato e portal renderizados na GPU](docs/imagens/portal-gpu.gif)

## Capítulo 3 — O aparelho na mão e a arma 3D

```bash
bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan
```

O aparelho segue a câmera e mira no ponto sólido sob a cruz da tela ([manual](docs/dispositivo-mao.md)).

- **Propulsão real e simples:**
  - **CO₂ regulado** (`co2.toml`): cartucho de 12 g e regulador de 10 bar. Dá 38,8 m/s e 27,1 J por dose de 30 ml, com 20 cargas por cartucho;
  - **mola, estilo airsoft** (`spring.toml`): 40 m/s.
- **Ajuste automático de tiro:** o método de Newton calcula elevação e azimute para o jato cair no alvo apesar da gravidade, do arrasto e do vento.
- **Nivelamento com a saída:** o alvo sobe ou desce até a altura do centro da boca de saída, para o piso continuar dos dois lados.
- **Tela de 300×300:** mostra o telêmetro 4×4, se o portal e o corpo cabem, o ajuste de tiro, a energia **real** do disparo, a carga **fictícia** do campo e o rumo. `H` mostra uma cópia ampliada no canto.
- **Arma 3D (0.8.1):** cano quadrado, câmara de carga transparente, empunhadura de pistola, guarda-mato e uma **tela inclinada no topo** com a mesma imagem da CLI. `I` liga uma câmera de inspeção.
- **O fluido na superfície (0.10.0):** o gel molha a face que atinge e escorre como película, e a parede molhada escurece. Na boca do cano, o CO₂ do disparo forma uma nuvem branca curta.
- **Jato, respingo e mancha (0.11.0):** um gel de ~30 ml com tensão de escoamento sai num jato de ~9 mm. A ~2,8 m o jato se quebra em gotas; no impacto, cerca de um terço respinga, e o resto se espalha numa mancha que fica parada. Uma camada grossa escorre e pinga. Ao abrir, a boca absorve a mancha que estava onde ela cresce.
- **Portal ajustado perto das bordas (0.10.0):** se a abertura não cabe centrada na marca, ela desliza para dentro da parede, com a marca ainda dentro dela. A tela mostra **PORTAL AJUSTADO**. Numa quina sem espaço, o disparo continua bloqueado.
- **Portal em qualquer superfície (0.11.0):** com `portal.surfaces="any"` (perfis do aparelho e da rede), o chão e as faces das caixas também aceitam a abertura. No chão, a elipse se alonga na direção do tiro. O corpo cai por ela e sai em pé pela outra boca; para voltar por uma boca no chão, precisa de `v² ≥ 2gh` (`too_slow_to_rise`). Família 55.
- **Vários portais e marca moldada (0.12.0):** cada tiro abre um portal novo sem fechar os anteriores, até 8 (`portal.max_open`) ou até acabar o fluido. Com `portal.drape=true` (perfis do aparelho e `mobile`), a marca é a seção do jato projetada sobre a cena: dobra da caixa de teste para o chão, se alonga com o ângulo do tiro e mantém a área da dose. O corpo atravessa por qualquer face molhada. Família 57.
- **Boca líquida (0.12.0):** a boca é uma película fina do gel. Reflete pouco de frente e vira espelho de lado (Fresnel e Airy), tremula com as ondas do impacto e tem menisco na borda. Em volta, a luz é desviada pela garganta de Ellis (`render.rift.throat_ratio`). O anel neon virou um brilho fraco. Família 58.
- **Som sintetizado (0.11.0):** arma, líquido, portal e ambiente, gerados no código e espacializados pela câmera. `--volume`, `--mute` e `--audio-out arquivo.wav` nos modos sem janela. Sem dispositivo, a janela segue em silêncio. [Manual](docs/som.md), família 56.

![Arma 3D vista pela câmera de inspeção](docs/pesquisa/modelo-arma-2026-10-18/960x640/device-inspect.png)

## Capítulo 4 — A página do tecido do espaço-tempo

```bash
bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan --spacetime-web
# abra http://127.0.0.1:8787/ no navegador, ao lado da janela
```

Uma página web acompanha a simulação ao vivo, 10 vezes por segundo, e desenha o espaço-tempo calculado pelas equações de Einstein ([manual](docs/tecido-espaco-tempo.md)):

- **Azul — a Terra**, que domina tudo:
  - o poço do planeta (cena, ISS, GPS);
  - a curvatura da esfera sob o chão;
  - os relógios contra um relógio distante (−22 ms por ano);
  - a diferença de potencial entre as duas bocas.
- **Ciano — as massas da cena:** corpo, arma e dose, com a energia fictícia convertida em massa por `E/c²`.
- **Laranja — zoom do disparo:** o poço da dose, centenas de vezes mais raso que o do corpo.
- **Magenta — a garganta de Ellis** de cada boca, em metros reais, com a densidade de energia negativa que ela exigiria.

O servidor usa só a biblioteca padrão do Rust e escuta apenas em `127.0.0.1`. A página não carrega nada da internet. Sem janela, a CLI grava a página de um instante:

```bash
bash scripts/run.sh spacetime --config config/network/traversal.toml --at 6 --html output/tecido.html
```

![Página do tecido do espaço-tempo com o par estável](docs/pesquisa/terra-espaco-tempo-2026-10-19/arquivo-estavel.png)

## Capítulo 5 — A linha de comando

Todos os comandos rodam por `bash scripts/run.sh <comando>`. Os que gravam arquivos exigem uma pasta de saída nova.

| Comando | O que faz | Exemplo |
|---|---|---|
| `check` | Valida a configuração e lista as hipóteses | `bash scripts/run.sh check` |
| `plan` | Plano de destino e energia, sem consumir nada | `bash scripts/run.sh plan --config config/network/demo.toml --destination 0` |
| `conditions` | Atmosfera, primeiro sólido, impacto previsto e motivos de bloqueio | `bash scripts/run.sh conditions --config config/adverse/rain-wind.toml --at 0.3` |
| `aim` | Cálculo de tiro do aparelho na mão (JSON e PNG da tela) | `bash scripts/run.sh aim --config config/handheld/co2.toml --from 0.16,1.47,-0.15 --to 0,1.62,4 --display output/aparelho.png` |
| `spacetime` | Estado do tecido do espaço-tempo (JSON e página HTML) | `bash scripts/run.sh spacetime --config config/network/traversal.toml --at 6 --html output/tecido.html` |
| `simulate` | Ciclo completo: CSV, eventos, manifesto de replay e PNGs | `bash scripts/run.sh simulate --seconds 70 --output output/runs/demo` |
| `replay` | Reexecuta um manifesto e confere estado e eventos | `bash scripts/run.sh replay output/runs/demo/run.json` |
| `render` | Um quadro do HUD num instante simulado | `bash scripts/run.sh render --at 5 --output output/previews/portal.png` |
| `predict` | Impacto previsto e propagação de incerteza | `bash scripts/run.sh predict --speed-sigma 1 --angle-sigma-degrees 0.5` |
| `benchmark` | Custo de um tick nesta máquina | `bash scripts/run.sh benchmark --ticks 100000` |
| `calibrate` | Ajusta velocidade, arrasto e dose a partir de observações | `bash scripts/run.sh calibrate --data calibration/examples/synthetic.json --output output/calibration/exemplo` |
| `calibration-demo` | Exercita a calibração com dados sintéticos | `bash scripts/run.sh calibration-demo --output output/calibration/demo` |
| `fluid-demo` | Bancada visual do fluido PBF | `bash scripts/run.sh fluid-demo --output output/fluids/teste` |

Cenários de comandos por tick ficam em [`scenarios/`](scenarios/). O replay exige **a mesma versão do motor** que gravou o manifesto. Detalhes em [docs/motor-rust.md](docs/motor-rust.md) e [docs/calibracao.md](docs/calibracao.md).

---

# Parte II — Engenharia

## Capítulo 6 — Arquitetura

O motor é um workspace Cargo com quatro pacotes ([detalhes](docs/arquitetura.md)):

```text
                 ┌──────────────────────────┐
   comandos ───► │ portal-core              │ ──► eventos (DomainEvent)
 (Command)       │ física, estados, rede,   │ ──► retrato (Snapshot)
                 │ corpo, aparelho, tecido  │
                 │ f64 · SI · passo fixo    │
                 └────────────┬─────────────┘
                              │ Snapshot
              ┌───────────────┼──────────────────┐
              ▼               ▼                  ▼
      ┌──────────────┐ ┌──────────────┐  ┌────────────────────┐
      │ portal-render│ │ portal-cli   │  │ portal-desktop     │
      │ HUD, PBF,    │ │ comandos,    │  │ winit + wgpu/WGSL, │
      │ óptica, PNG, │ │ replay, CSV, │  │ controles, servidor│
      │ tela, página │ │ calibração   │  │ do tecido (SSE)    │
      └──────────────┘ └──────────────┘  └────────────────────┘
```

**Princípios que não mudam** (ver [AGENTS.md](AGENTS.md)):

1. **Núcleo determinístico.** `portal-core` usa `f64` e unidades SI, e avança com `Simulation::step(&[Command])` em passo fixo (1/240 s por padrão). Ele não conhece janela, GPU, arquivos nem relógio de parede. Os mesmos comandos produzem os mesmos bits, e é isso que torna o **replay** possível.
2. **Física no núcleo, desenho fora.** O renderer e o desktop só leem o `Snapshot`. O fluido PBF visual roda na CPU; superfície, material, portal e efeitos rodam em shaders WGSL.
3. **Sem `unsafe`** (`unsafe_code = "forbid"`) e **sem atualizar dependências por acidente.**
4. **Honestidade de rótulos.** Toda regra fictícia é chamada de fictícia no código, na interface e nos documentos.

O `Snapshot` traz estado, tempo, energia, fluido, abertura, projétil, impacto, par de bocas, pose do aparelho, solução de tiro e registro de energia do campo. Os `DomainEvent` registram o que aconteceu dentro de cada tick: `Impact`, `PropellantUsed`, `CommandRejected { reason }` e outros. Recusas sempre têm um motivo explícito.

## Capítulo 7 — Configuração e perfis

A configuração ativa está em [`config/default.toml`](config/default.toml) e é validada ao carregar. Valores-padrão:

- reservatório de 120 mL e doses de 15 mL;
- 40 m/s na saída;
- parede a 4 m;
- passo de 1/240 s;
- reator fictício de 5 MW, limiar de disparo de 10 MJ e capacidade de 300 MJ.

São hipóteses não calibradas, exceto as constantes convencionais.

| Pasta | Perfis |
|---|---|
| `config/network/` | `traversal` (travessia), `mobile` (vertical, toque), `demo` (destinos WGS84) |
| `config/handheld/` | `co2`, `spring` |
| `config/visual/` | `gpu-portal`, `rift`, `liquid` |
| `config/adverse/` | chuva e vento, neve, neblina, calor, interior, vento forte, obstrução, alvo distante, sem sólido |

Seções sem valor no arquivo usam os padrões e mantêm o comportamento anterior. O contrato completo está em [docs/motor-rust.md](docs/motor-rust.md) e [docs/modelos-fisicos.md](docs/modelos-fisicos.md).

---

# Parte III — A matemática

## Capítulo 8 — As 58 famílias de equações

Cada família é uma pasta `docs/matematica/NN-nome/` com:

- `README.md`: símbolos, unidades, hipóteses, derivação, exemplo numérico, código e testes;
- `equacoes.mml`: a mesma matemática em MathML, copiada no [visualizador](docs/matematica/index.xhtml).

Os exemplos numéricos são recalculados pelo [verificador documental](scripts/verify-docs.py) no CI. A tabela de correspondência com o código está em [docs/calculos-implementados.md](docs/calculos-implementados.md).

Legenda da natureza: **F** física conhecida · **E** engenharia ou modelo efetivo · **N** método numérico · **H** relatividade hipotética · **R** regra de projeto fictícia · **V** efeito visual.

### 8.1 Mecânica e balística

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [01](docs/matematica/01-gravidade-uniforme/README.md) | Gravidade uniforme | `a_g = −g_n ê_y`, `F = m a_g` | F |
| [02](docs/matematica/02-gravidade-newtoniana/README.md) | Gravidade central e altitude | `g(h) = GM/(R+h)²`, `a = −GM r/‖r‖³` | F |
| [03](docs/matematica/03-volume-massa-gota/README.md) | Volume, massa e esfera equivalente | `m = ρV`, `r = (3V/4π)^(1/3)` | F |
| [04](docs/matematica/04-velocidade-saida-pressao/README.md) | Velocidade de saída por pressão | `v = √(2Δp/ρ)` (Bernoulli ideal) | E |
| [05](docs/matematica/05-arrasto/README.md) | Arrasto com vento | `F_d = −½ ρ_ar C_d A ‖u‖u`, `u = v − w` | E |
| [06](docs/matematica/06-balistica-rk4/README.md) | Integração Runge–Kutta de 4ª ordem | `y_{n+1} = y_n + h(k₁+2k₂+2k₃+k₄)/6` | N |
| [07](docs/matematica/07-queda-livre-referencia/README.md) | Solução exata sem arrasto | `x(t) = x₀ + v₀t + a_g t²/2` | F |
| [08](docs/matematica/08-impacto-plano/README.md) | Impacto entre duas amostras | `α = d₀/(d₀−d₁)`, `x = x₀ + α(x₁−x₀)` | N |
| [22](docs/matematica/22-distancia-sensor/README.md) | Distância por tempo de voo | `d = v Δt/2` | F |
| [23](docs/matematica/23-incerteza-impacto/README.md) | Propagação de incerteza | `Σ_out ≈ J Σ_in Jᵀ` | N |
| [27](docs/matematica/27-atmosfera-umida/README.md) | Densidade do ar úmido | `ρ = (p−e)/(R_d T) + e/(R_v T)`, Magnus para `e_s` | F |
| [28](docs/matematica/28-vento-rajadas/README.md) | Vento com rajadas | `w(t) = w̄ + A sen(ωt + φ)` | E |
| [29](docs/matematica/29-distancia-solidos/README.md) | Primeiro sólido no raio | planos e caixas por "slabs": `t_near ≤ t_far` | N |
| [30](docs/matematica/30-condicoes-disparo/README.md) | Envelope de disparo | conjunção de limites de clima, alcance e alvo | R |

### 8.2 Fluido e reologia

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [09](docs/matematica/09-reologia-lei-potencia/README.md) | Viscosidade por lei de potência | `μ = K γ̇^(n−1)` | E |
| [10](docs/matematica/10-consumo-fluido/README.md) | Dose e autonomia | `N = ⌊V/V_dose⌋` | F |
| [31](docs/matematica/31-particulas-kernels/README.md) | Partículas e kernels SPH | `W_poly6 = 315/(64πh⁹)(h²−r²)³` | N |
| [32](docs/matematica/32-fluido-pbf/README.md) | Fluido por restrições de posição (PBF) | `λ = −C/(Σ‖∇C‖² + ε)` | N/V |
| [33](docs/matematica/33-superficie-fluido/README.md) | Superfície em espaço de imagem | profundidade + filtro bilateral | V |
| [34](docs/matematica/34-optica-fluido/README.md) | Reflexão, refração e absorção | Fresnel, Snell, `T = e^(−σL)` | F/V |
| [51](docs/matematica/51-pelicula-molhamento/README.md) | Película, drenagem e parede molhada | Nusselt `u = n/(2n+1)(ρg/K)^{1/n} δ^{(n+1)/n}`; Lekner–Dorf `a_w = a(1−r_e)(1−r_i)/(1−a r_i)` | F/V |
| [53](docs/matematica/53-jato-respingo/README.md) | Quebra do jato, respingo e mancha | Pilch–Erdman `We_g > 12(1+1,077 Oh^1,6)`; Mundo `K = We^½ Re^¼ > 57,7`; Laan `β`; calota `V = πh(3a²+h²)/6` | F/V |
| [54](docs/matematica/54-pelicula-escoamento/README.md) | Película com tensão de escoamento | `τ_w = ρgδ ≤ τ_y` parada; `u = u_p(1 − (1−ξ)n/(2n+1))` | F/V + R |
| [56](docs/matematica/56-som-sintetizado/README.md) | Som sintetizado e espacialização | `c = 331,3√(1+T/273,15)`, `g = r₀/r`, `L = g cos θ`, `R = g sin θ`, `τ = r/c` | F/V |

### 8.3 Relatividade

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [14](docs/matematica/14-metrica-ellis/README.md) | Métrica de Ellis | `ds² = −c²dt² + dℓ² + (ℓ²+b²)dΩ²` | H |
| [15](docs/matematica/15-geodesicas-nulas/README.md) | Caminho da luz pela garganta | `dp/ds = ℓL²/(ℓ²+b²)²`, `p² + L²/(ℓ²+b²) = 1` | H |
| [16](docs/matematica/16-camera-raios/README.md) | Raios da câmera | direção por pixel e momento angular `L = r₀ sen α` | N |
| [17](docs/matematica/17-mapa-deflexao/README.md) | Mapa de deflexão em cache | interpolação do resultado das geodésicas | N |
| [18](docs/matematica/18-escala-energia-teorica/README.md) | Escala de energia | `E* = b c⁴/G` (só análise dimensional) | H |
| [39](docs/matematica/39-campo-distorcao/README.md) | Distorção ao redor do portal | potencial compacto `ψ = (k/2) ln(1+r²/ε²) w³` | V |
| [40](docs/matematica/40-abertura-fenda/README.md) | Abertura em fenda | largura `σ(A)` com suavização `3x² − 2x³` | V |
| [41](docs/matematica/41-navegacao-geodesica/README.md) | Coordenadas WGS84 | elipsoide → ECEF → leste-cima-norte | F |
| [42](docs/matematica/42-par-portais/README.md) | Transformação entre as bocas | `p_B = c_B + R_AB (p_A − c_A)`, `det R = 1` | R |
| [50](docs/matematica/50-tecido-espaco-tempo/README.md) | Tecido do espaço-tempo | campo fraco `g₀₀ = −(1+2Φ/c²)`; Ellis `ρc² = −c⁴b²/(8πG r⁴)`; Terra `Φ_T = −GM_T/‖p + R_T ŷ‖` | F + H |

A família 50 resume a relatividade do projeto:

- **Campo fraco (F).** Longe de buracos negros, as equações de Einstein dão `g₀₀ = −(1+2Φ/c²)`. Isso faz relógios mais fundos no poço andarem mais devagar, e a geodésica desse `g₀₀` é exatamente a queda newtoniana. A dose cai porque o tempo passa mais devagar perto da Terra. As correções que a balística deixa de fora são de ~10⁻¹⁰ m num tiro de 4 m.
- **Relógios (F).** Um relógio na cena perde `−6,97×10⁻¹⁰` em relação a um distante: cerca de 22 ms por ano, o efeito que o GPS corrige. Subir 1 m adianta o relógio em `g/c² = 1,09×10⁻¹⁶`.
- **Garganta (H).** As equações de Einstein lidas "ao contrário" dizem que a garganta de Ellis precisa de densidade de energia **negativa** e viola a condição de energia nula (`ρc² + p_r < 0`). A integral dessa densidade vale `−πc⁴b/(2G) = −(π/2)E*`, cerca de uma massa de Júpiter para `b = 0,95 m`.
- **Bocas no poço da Terra (F + H).** Cada boca fica num potencial diferente. Atravessar exigiria `m·ΔΦ`, e os relógios das duas bocas se afastam com o tempo (Frolov–Novikov, 1990).

### 8.4 Energia e campo fictício

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [11](docs/matematica/11-carga-capacitor/README.md) | Carga do reator | `dE/dt = ηP − P_aux` | R |
| [12](docs/matematica/12-dreno-estabilidade/README.md) | Dreno e estabilidade | `E(t) = max(0, E₀ − P_dreno t)` | R |
| [37](docs/matematica/37-carga-conflito/README.md) | Fluxos opostos na carga | interferência visual `P·N` | V |
| [43](docs/matematica/43-energia-campo/README.md) | Orçamento do campo e fases | `E_alvo = max(E_legado, E_disparo + E_g + E_abertura + P T + E_reserva)` | R |

Fases opostas sempre têm energia **positiva** contabilizada. Nenhuma energia é criada ou cancelada por identidade de fase.

### 8.5 Renderização

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [13](docs/matematica/13-geometria-elipse/README.md) | Máscara elíptica | `(u/b_e)² + (v/a_e)² ≤ 1` | V |
| [20](docs/matematica/20-orcamento-renderizacao/README.md) | Orçamento de pixels | `N = W·H`, `T_quadro = 1000/f` ms | E |
| [21](docs/matematica/21-transmissao-display/README.md) | Transmissão para display | `B = W·H·b/8`, taxa `B·f` | E |
| [24](docs/matematica/24-temporizadores-animacao/README.md) | Abertura e colapso | `a = 3q² − 2q³` | R/V |
| [35](docs/matematica/35-rasterizacao-gpu/README.md) | Profundidade e espessura na GPU | interseção raio-esfera por partícula | V |
| [36](docs/matematica/36-portal-dinamico/README.md) | Borda e ondas do portal | soma de senoides no ângulo | V |
| [38](docs/matematica/38-composicao-hdr/README.md) | Bloom e compressão tonal | `C/(1+C)` e composição sRGB | V |
| [58](docs/matematica/58-optica-liquida/README.md) | Óptica da boca líquida | Airy `R = 4r² sin²(δ/2)/((1−r²)² + 4r² sin²(δ/2))`, `c = √(2σ/(ρh))`, `α = 2K(1/ρ) − π` | F/H/V |

### 8.6 Corpo e travessia

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [44](docs/matematica/44-corpo-humano/README.md) | Cápsula do corpo dentro da elipse | contenção conservadora da cápsula | E |
| [45](docs/matematica/45-locomocao/README.md) | Caminhada, pulo e câmera | aceleração limitada e subpassos | N |
| [46](docs/matematica/46-travessia-corporal/README.md) | Cruzamento pela frente | `τ = d₀/(d₀−d₁)` com `d₀ > 0`, `d₁ ≤ 0` | R |

### 8.7 O aparelho

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [47](docs/matematica/47-propulsao-co2/README.md) | Propulsão por CO₂ | Span–Wagner `ln(p_sat/p_c) = (T_c/T)Σ a_i τ^k_i`; `v = C_d √(2Δp/ρ)` | F/E |
| [48](docs/matematica/48-propulsao-mola/README.md) | Propulsão por mola | `E = ½kx²`, `v = √(2ηE/m)` | F/E |
| [49](docs/matematica/49-dispositivo-mao/README.md) | Pose, telêmetro, ajuste de tiro e tela 3D | Newton `x_{k+1} = x_k − J⁻¹e(x_k)` | N/R |
| [52](docs/matematica/52-ancoragem-borda/README.md) | Abertura ancorada na marca perto das bordas | `c = clamp(marca)`, aceita se `(Δx/(a−m))² + (Δy/(b−m))² ≤ 1` | R |
| [55](docs/matematica/55-portal-superficies/README.md) | Portal em qualquer superfície e travessia pelo chão | eixo longo `u` segue o tiro no chão; elipse afim ao círculo unitário; sai do chão se `v_n² ≥ 2gh` | R |
| [57](docs/matematica/57-portal-moldado/README.md) | Portal moldado ao terreno | `A = V/h_p`, `πab = A cos θ`, `b = κa`, `D = b(1 + tan θ)` | R |

### 8.8 Tempo, calibração e validação

| Família | O que calcula | Equação principal | Natureza |
|---|---|---|---|
| [19](docs/matematica/19-relogio-passo-fixo/README.md) | Relógio de passo fixo | acumulador `A`, `N = ⌊A/h⌋`, interpolação `α` | N |
| [25](docs/matematica/25-ajuste-parametros/README.md) | Ajuste de parâmetros | mínimos quadrados, Huber e Levenberg–Marquardt | N |
| [26](docs/matematica/26-validacao-calibracao/README.md) | Validação da calibração | RMSE, viés e condicionamento de `J` | N |

### 8.9 Real × hipótese

| Pergunta | Resposta do projeto |
|---|---|
| A dose voaria assim? | Sim, dentro do modelo: gravidade, arrasto e vento são reais. Os parâmetros (velocidade, `C_d`) não foram medidos |
| O CO₂ daria 38,8 m/s? | Estimativa de engenharia: gás ideal, cartucho isotérmico, sem calibração |
| Os relógios mudariam como mostrado? | Sim. São efeitos medidos em laboratório (relógios ópticos) e corrigidos no GPS |
| O portal abriria? | **Não há física conhecida para isso.** A garganta exigiria energia negativa da ordem de uma massa de Júpiter |
| A distorção ao redor é real? | Desde a 0.12.0, é a deflexão exata das geodésicas de Ellis (família 58), mas aplicada a uma garganta hipotética, com o raio como parâmetro livre. A tela artística das famílias 39–40 continua como opção |
| A boca refletiria assim? | Se fosse uma película de gel de ~10 µm, sim: Fresnel, Airy e as ondas de película livre são física conhecida. A película sobre a garganta é a hipótese |
| A marca se moldaria assim? | É regra de projeto: a seção do jato projetada sobre a cena com a área da dose. O líquido real não para numa elipse exata |
| O gel escorreria assim na parede? | Dentro do modelo, sim: película de Nusselt e espalhamento de Laan com a reologia do núcleo, que não foi medida. A tensão superficial é suposta |
| O portal pode deslizar para longe da marca? | É regra de projeto: o campo é fictício. A marca precisa ficar dentro da abertura |
| A energia do campo é real? | Não. É um orçamento fictício, mantido consistente e sempre positivo |

---

# Parte IV — História

## Capítulo 9 — Decisões de projeto

As decisões formais estão em [docs/decisoes/](docs/decisoes/README.md), no formato ADR:

| ADR | Decisão | Por quê |
|---|---|---|
| [0001](docs/decisoes/0001-rust.md) | **Rust** para todo o motor; o esqueleto Python foi retirado | Execução nativa, segurança de memória verificada pelo compilador, um só código de produção |
| [0002](docs/decisoes/0002-nucleo-modular.md) | Núcleo modular, com portas e adaptadores | Física testável sem janela; CLI, renderer e desktop são adaptadores |
| [0003](docs/decisoes/0003-backend-grafico.md) | Backend gráfico escolhido por capacidades **medidas** (wgpu: Vulkan/GLES) | Não prometer fallback que o driver não oferece |
| [0004](docs/decisoes/0004-modelos-fisicos.md) | Referência física **antes** de otimizar | RK4 e Ellis na CPU em `f64` servem de base para LUT e GPU |
| [0005](docs/decisoes/0005-superficie-gpu.md) | Superfície e efeitos do fluido por rasterização na GPU | Desempenho visual sem tirar a referência da CPU |
| [0006](docs/decisoes/0006-fenda-campo-compacto.md) | Fenda visual por campo compacto | Distorção local, com gradiente analítico e suporte finito |
| [0007](docs/decisoes/0007-rede-energia-fluido.md) | Destino, energia no fluido e par conectado | Orçamento coerente e auditável, ainda que fictício |
| [0008](docs/decisoes/0008-corpo-e-travessia.md) | Corpo cinemático e travessia bidirecional | Cápsula conservadora; passa só se o corpo inteiro couber |

Decisões tomadas depois, registradas em [docs/CONTEXTO.md](docs/CONTEXTO.md):

- **Bocas unilaterais (0.7.3).** Só a frente conecta; o verso é parede.
- **Nivelamento com a saída (0.8.0).** O alvo vai para a altura do centro da saída, para o piso continuar.
- **Servidor web sem dependências (0.9.0).** `std::net` e SSE, escutando só em `127.0.0.1` por padrão.
- **Trajetória sem correções pós-newtonianas (0.9.1).** Elas são de ~10⁻¹⁰ m e quebrariam os replays sem efeito mensurável. A estimativa aparece na página.
- **Fluido que molha a superfície (0.10.0).** O gel passa a aderir e a escorrer como película, em vez de quicar e cair. Partículas assentadas saem do cálculo de pressão, o que tirou o travamento do impacto.
- **Abertura que desliza para caber (0.10.0).** Perto de uma borda, o centro do portal vai para dentro da parede, e a marca de fluido continua dentro da abertura. A regra fica ligada nos perfis do aparelho e da rede e desligada no `Config` padrão.
- **Portal em qualquer face, padrão na parede (0.11.0).** O chão e as caixas aceitam a abertura só com `portal.surfaces="any"`. O `Config` padrão mantém a parede-alvo, para os replays e cenários antigos não mudarem de comportamento.
- **Sair do chão exige subir (0.11.0).** Uma boca no chão só devolve o corpo se `v² ≥ 2gh`. Sem essa regra, o corpo sairia sem altura e cairia de novo no portal.
- **Som gerado no código, fora do núcleo (0.11.0).** Nenhum arquivo de áudio entra no repositório, e o núcleo continua sem som e determinístico. O `cpal` fica só no desktop, e o sintetizador puro é testável sem placa de som.
- **Vários portais com orçamento por passo (0.12.0).** Um tiro novo não fecha os anteriores. Sem energia para todos no passo, os mais antigos fecham primeiro; o campo de cada um volta como calor.
- **Marca moldada em vez de elipse plana (0.12.0).** A área vem da dose (`A = V/h_p`), e a forma vem da seção do jato e da incidência. Assim a caixa de teste, menor que a elipse, aceita o tiro. O `Config` padrão e o perfil `traversal` continuam com a abertura plana.
- **Película livre e lente de Ellis, não água funda nem tela artística (0.12.0).** As ondas da boca usam a película com as duas faces livres, `c = √(2σ/(ρh))`, em vez da dispersão de águas profundas do plano. A lente usa a deflexão exata de Ellis, com o raio da garganta como parâmetro livre. A tela artística continua disponível.
- **Medição e homologação física ficam para a última etapa**, por decisão do autor.

## Capítulo 10 — Linha do tempo das versões

O projeto foi desenvolvido **sem controle de versão** até a publicação, em 2026-12-04. Essa história **não** foi recriada como commits com datas falsas: ela está aqui, no [CHANGELOG](CHANGELOG.md) e nos registros de testes em [docs/pesquisa/](docs/pesquisa/).

| Versão | O que trouxe |
|---|---|
| 0.1.0 | Fundação em Rust: CLI, configuração validada, unidades, balística RK4, estados, replay, HUD e óptica de Ellis |
| 0.2.0 | Clima, atmosfera, vento e rajadas, obstáculos, distância e envelope de disparo |
| 0.3.0 | Fluido PBF visual e referência na CPU da superfície |
| 0.4.0 | Superfície e material na GPU, portal crescente, HDR e bloom |
| 0.5.0 | Fenda e campo de distorção |
| 0.6.0 | Destinos WGS84, par de bocas conectado e orçamento de energia |
| 0.7.0 | Corpo humano, colisões e travessia de ida e volta |
| 0.7.1 | Controles por toque para celular e RDP |
| 0.7.2 | Navegação pelo mouse sem captura do cursor |
| 0.7.3 | Bocas unilaterais |
| 0.8.0 | Dispositivo na mão: mira, telêmetro, ajuste de tiro, CO₂/mola, tela 300×300 |
| 0.8.1 | Arma 3D com tela no topo e câmera de inspeção |
| 0.9.0 | Página do tecido do espaço-tempo (campo fraco e garganta de Ellis) |
| 0.9.1 | A Terra como fonte dominante; publicação no GitHub |
| 0.10.0 | Fluido que molha e escorre na superfície sem travar, nuvem de CO₂ e portal ajustado perto das bordas |
| 0.11.0 | Jato que se fragmenta, respingo, mancha visível e gel com tensão de escoamento; portal no chão e nas caixas, com travessia pelo chão; som sintetizado |
| 0.12.0 | Vários portais ao mesmo tempo; marca moldada ao terreno e travessia por qualquer face molhada; boca líquida (película fina, ondas, menisco) e lente de Ellis |

## Capítulo 11 — Complicações e superações

Cada caso está no formato **problema → causa → solução**, com o registro que guarda a evidência.

1. **O driver GLES recusou a renderização em ponto flutuante.**
   - Causa: o GLES disponível não aceitava alvos `RGBA32Float`, necessários à profundidade precisa das partículas.
   - Solução: Vulkan (inclusive por software, no llvmpipe) como caminho testado, e `--cpu-renderer` como referência.
   - Registro: [resultado GPU](docs/resultado-gpu.md).
2. **O corpo não cabia no portal.**
   - Causa: com a abertura de 0,90 × 1,90 m, um corpo de 1,75 m em pé junto ao chão não fica dentro da elipse.
   - Solução: abertura de 1,40 × 2,80 m no perfil de travessia, sem desligar colisões.
   - Registro: [travessia](docs/resultado-travessia.md).
3. **Imagem invertida ao olhar o verso do portal.**
   - Causa: o autor gravou a tela e encontrou a falha. A distorção externa deformava também o interior da passagem.
   - Solução: os raios dentro do par preservam a perspectiva (teste gráfico novo). Depois, as bocas se tornaram unilaterais.
   - Registros: [verso](docs/pesquisa/verso-portal-2026-10-18/README.md) e [unilateral](docs/pesquisa/unilateral-2026-10-18/README.md).
4. **O CO₂ nunca usava a fase de vapor.**
   - Causa: o volume de um disparo (17 mL) era maior que o do cartucho (16 mL).
   - Solução: equalização isotérmica `p = mRT/(V_c+V_s)` e corte por pressão mínima.
   - Registro: [dispositivo](docs/pesquisa/dispositivo-mao-2026-10-18/README.md).
5. **Mirando na altura dos olhos, o corpo não passava.**
   - Causa: a borda inferior do portal ficava a 0,22 m do chão.
   - Solução: nivelamento do alvo com o centro da saída.
   - Registro: [dispositivo](docs/pesquisa/dispositivo-mao-2026-10-18/README.md).
6. **A arma ficava fora do quadro.**
   - Causa: a pegada original deixava a tela cortada.
   - Solução: três posições testadas em 960×640 e adotada `(0,10; −0,14; 0,62)` m. Câmera de inspeção para ver a empunhadura. Nível de mip calculado sem derivadas, porque a amostragem ocorre em fluxo divergente.
   - Registro: [modelo 3D](docs/pesquisa/modelo-arma-2026-10-18/README.md).
7. **Verificadores antigos sobrescreviam registros históricos.**
   - Causa: cada script gravava o resultado na própria pasta. Rodá-los de novo apagou evidências antigas (duas vezes).
   - Solução: restauração a partir do pacote da versão 0.7.2 e regeneração sobre o estado documental reconstruído. Na publicação, o [verificador estável](scripts/verify-docs.py) passou a só ler.
   - Registro: [unilateral](docs/pesquisa/unilateral-2026-10-18/README.md).
8. **O disparo era invisível no mapa do espaço-tempo.**
   - Causa: o poço da dose é ~290 vezes mais raso que o do corpo.
   - Solução: escala logarítmica relativa e um zoom só do disparo.
   - Registro: [tecido](docs/pesquisa/tecido-espaco-tempo-2026-10-19/README.md).
9. **A Terra estava fora da página (0.9.0).**
   - Causa: o autor apontou a omissão. A Terra é, de longe, a fonte dominante.
   - Solução: a 0.9.1 acrescentou o poço do planeta, a curvatura, os relógios contra o infinito, a rotação e a diferença de potencial entre as bocas.
   - Registro: [Terra](docs/pesquisa/terra-espaco-tempo-2026-10-19/README.md).
10. **Cancelamento numérico.**
    - Causa: subtrair dois potenciais da Terra de ~6×10⁷ J/kg para obter 10⁻⁴ perdia ~10⁻⁵ de precisão.
    - Solução: forma estável `ΔΦ = GM(r_p² − r_q²)/(r_p r_q (r_p + r_q))`. O teste confere 10⁻¹¹.
11. **Um verificador que aprovava sem conferir.**
    - Causa: a tolerância absoluta de 10⁻¹² aceitava qualquer valor pequeno (10⁻²¹, 10⁻³⁹).
    - Solução: tolerância só relativa. Os 114 exemplos passam nessa regra mais rígida.
12. **Contexto perdido entre máquinas e sessões.**
    - Causa: sem Git, o trabalho mudou de computador por ZIP.
    - Solução: [AGENTS.md](AGENTS.md) e [docs/CONTEXTO.md](docs/CONTEXTO.md) guardam as decisões de forma portátil. Agora existe este repositório.
13. **A simulação travava ao abrir o portal (0.9.1, com Vulkan).**
    - Causa: o autor gravou a tela. O quadro passava de ~3 ms para ~300 ms durante 2,4 s, e o atraso se acumulava. Não era a GPU: o fluido na CPU remontava a vizinhança 6 vezes por subpasso, num `HashMap` com SipHash, a 480 Hz. Além disso, o líquido quicava na parede e ficava ativo no chão.
    - Solução: vizinhança montada uma vez por subpasso, numa tabela de hash espacial que devolve as mesmas vizinhas na mesma ordem; subpassos de 1/240 s; e a película assentada sai do cálculo de pressão. Nesta máquina, o disparo passou de 23 ms por quadro em média (58 ms no pior) para cerca de 1,5 ms (23 ms no pior quadro, o do impacto).
14. **A película se empilhava em 8 mm.**
    - Causa: o critério de assentamento olhava só a velocidade, e a velocidade relaxada já era a da drenagem antes de a pressão espalhar o líquido.
    - Solução: assentar só quando, além de lenta, a partícula está sem compressão (`ρ ≤ 1,02`). A mancha passou a ter ~5,3 cm, perto dos 5,8 cm da correlação de Laan.
15. **A película não aparecia na imagem.**
    - Causa: um gel transparente de 3 mm quase não absorve nem reflete luz. Na vida real também é assim.
    - Solução: o escurecimento de superfície molhada de Lekner e Dorf. Depois, um teste da elipse da boca, para a mancha não aparecer flutuando dentro do portal aberto.
17. **O gel antigo não respingava, e o novo sumia da imagem (0.11.0).**
    - Causa: o gel que engrossava (`Oh≈360`) não podia se quebrar nem respingar. Com o gel novo, o spray virava partículas soltas, e uma película real (~0,4 mm) é muito mais fina que uma partícula (3,4 mm), então a mancha saía pontilhada.
    - Solução: gotas em grupos de 6 partículas; espalhamento de Laan no impacto; e cada partícula na superfície desenhada como uma calota pousada com o próprio volume. O critério de Mundo ganhou o limite `Oh<1`, sem o qual o gel antigo "respingaria".
16. **Perto das quinas o disparo era recusado.**
    - Causa: a abertura precisava caber centrada no ponto de impacto.
    - Solução: a regra de ancoragem da [família 52](docs/matematica/52-ancoragem-borda/README.md).
    - Registro: [fluido e borda](docs/pesquisa/fluido-portal-borda-2026-12-29/README.md).

---

# Parte V — Qualidade e colaboração

## Capítulo 12 — Testes e integração contínua

```bash
bash scripts/check.sh                                            # formatação, Clippy (avisos = erros), 139 testes
bash scripts/cargo.sh test -p portal-desktop -- --ignored --test-threads=1   # 8 testes gráficos, 1 medição e 1 de dispositivo de som
python3 -I scripts/verify-docs.py                                # links, âncoras, MathML e exemplos numéricos
```

- **139 testes automáticos**, entre eles:
  - física e recursos;
  - óptica de Ellis (com convergência);
  - replay e PNG;
  - calibração e ambiente;
  - fluido PBF, película na parede e drenagem;
  - abertura ajustada perto das bordas e em qualquer superfície;
  - quebra do jato, respingo e película com tensão de escoamento;
  - vários portais abertos, limite e orçamento de energia;
  - marca moldada: dobra na caixa, tiro rasante, ida e volta por qualquer face;
  - óptica da boca: integral elíptica, deflexão de Ellis contra o traçador de geodésicas, película fina e ondas;
  - corpo, travessia (inclusive pelo chão) e mouse/toque;
  - som: espacialização, atraso, duração, nível e determinismo;
  - aparelho na mão e propulsão;
  - espaço-tempo, incluindo a integral numérica da energia da garganta contra a fórmula fechada.
- **8 testes gráficos** (`--ignored`): carga, crescimento, oclusão, pausa, distorção, perspectiva pelos dois lados do par, faces unilaterais, a arma 3D com a tela no topo, o portal no chão e a marca moldada na caixa com várias bocas ao mesmo tempo.
- **1 teste de dispositivo de som** (`--ignored`): abre a saída padrão com volume zero e confere que o callback consome as amostras. O CI o pula, porque não tem placa de som.
- **1 medição de desempenho** (`--ignored`, em `--release`): o custo por quadro do disparo do perfil de CO₂, na máquina em que roda. É diagnóstico de desenvolvimento, não homologação:

  ```bash
  bash scripts/cargo.sh test --release -p portal-render --test liquid_perf -- --ignored --nocapture
  ```

- **1 medição da GPU** (`--ignored`, em `--release`): o tempo do quadro com 0, 1 e 8 bocas, no adaptador físico se houver. Também é diagnóstico:

  ```bash
  PORTAL_PERF_FRAMES=60 bash scripts/cargo.sh test --release -p portal-desktop -- --ignored --nocapture frame_time_with_eight_mouths
  ```

**Integração contínua** ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)), em toda branch do Git Flow e em todo Pull Request:

| Job | O que faz |
|---|---|
| `check` | Formatação, Clippy e testes, com o Rust de `rust-toolchain.toml` |
| `gpu` | Os 8 testes gráficos e a medição curta com **Vulkan por software** (Mesa lavapipe) |
| `docs` | Verificador documental somente leitura |
| `release-build` | Build release travado de `portal-desktop` e `portal-cli` |

Cada tag `vX.Y.Z` dispara [`.github/workflows/release.yml`](.github/workflows/release.yml), que compila e publica os binários Linux com as notas do [CHANGELOG](CHANGELOG.md).

**O que o CI não cobre:** GPU física, janela de verdade, RDP, celular, FPS, som audível e o hardware alvo. Vulkan por software confere o resultado dos shaders, não o desempenho nem os drivers. A homologação física é a última etapa ([hardware e drivers](docs/hardware-e-drivers.md)).

## Capítulo 13 — Como contribuir

O guia completo está em [CONTRIBUTING.md](CONTRIBUTING.md). Em resumo:

- **Git Flow:**
  - `main` recebe só versões lançadas, com tag assinada;
  - `develop` integra o trabalho;
  - o trabalho novo sai em `feature/*` a partir de `develop`;
  - as versões passam por `release/*`, e as correções urgentes por `hotfix/*`.
- **Commits e tags assinadas** com chave SSH. Mensagens em Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`…).
- **Antes do Pull Request:**
  - `scripts/check.sh`;
  - os testes gráficos, se mudar a GPU;
  - MathML e visualizador, se houver cálculo novo;
  - `scripts/verify-docs.py`;
  - `CONTEXTO` e `CHANGELOG` atualizados.

---

# Apêndices

## Apêndice A — Glossário

| Termo | Significado |
|---|---|
| **Garganta (throat)** | A parte mais estreita de um buraco de minhoca; na métrica de Ellis, raio `b` em `ℓ = 0` |
| **Métrica de Ellis** | Solução estática e esférica de um buraco de minhoca atravessável (Ellis, 1973) |
| **Geodésica nula** | Caminho da luz no espaço-tempo curvo |
| **Campo fraco** | Regime em que `‖Φ‖/c² ≪ 1`: as equações de Einstein se reduzem a um potencial |
| **Condição de energia nula (NEC)** | `ρc² + p ≥ 0` para matéria comum; a garganta a viola |
| **Diagrama de imersão** | A fatia equatorial do espaço curvo desenhada como superfície em 3D: o funil |
| **Raio de Schwarzschild** | `2GM/c²`: tamanho que uma massa teria como buraco negro |
| **RK4** | Método de Runge–Kutta de 4ª ordem |
| **PBF** | *Position Based Fluids*, fluido por restrições de posição |
| **Snapshot / DomainEvent** | Retrato do estado e eventos de um passo do núcleo |
| **Replay** | Reexecução idêntica de comandos gravados, com a mesma versão |
| **Unilateral** | Boca que só conecta pela frente |
| **lavapipe / llvmpipe** | Implementações de Vulkan/OpenGL por software (Mesa) |
| **ADR** | *Architecture Decision Record*, registro de decisão |

## Apêndice B — Constantes e unidades

Todo o núcleo usa unidades SI e `f64`.

| Constante | Valor | Uso |
|---|---|---|
| `c` | 299 792 458 m/s | Relatividade, óptica |
| `G` | 6,67430×10⁻¹¹ m³ kg⁻¹ s⁻² (CODATA) | Gravidade, Ellis, tecido |
| `g_n` | 9,80665 m/s² | Gravidade padrão |
| `M_T`, `R_T` | 5,9722×10²⁴ kg; 6,371×10⁶ m | Terra (esfera) |
| `ω_T` | 7,292115×10⁻⁵ rad/s | Rotação da Terra |
| WGS84 `a`, `f` | 6 378 137 m; 1/298,257223563 | Geodesia |
| CO₂ `T_c`, `p_c` | 304,1282 K; 7,3773 MPa | Span–Wagner |
| `R_CO₂` | 188,924 J/(kg·K) | Gás ideal |
| Passo | 1/240 s | Relógio do núcleo |

## Apêndice C — Referências

- A. Einstein, *Die Feldgleichungen der Gravitation* (1915); *Die Grundlage der allgemeinen Relativitätstheorie* (1916).
- H. G. Ellis, "Ether flow through a drainhole", *J. Math. Phys.* 14, 104 (1973).
- M. S. Morris, K. S. Thorne, "Wormholes in spacetime and their use for interstellar travel", *Am. J. Phys.* 56, 395 (1988).
- V. P. Frolov, I. D. Novikov, "Physical effects in wormholes and time machines", *Phys. Rev. D* 42, 1057 (1990).
- O. James et al., "Visualizing Interstellar's Wormhole", *Am. J. Phys.* 83, 486 (2015).
- R. Span, W. Wagner, equação de estado do CO₂, *J. Phys. Chem. Ref. Data* 25, 1509 (1996).
- N. Ashby, "Relativity in the Global Positioning System", *Living Rev. Relativ.* 6, 1 (2003).
- C. W. Chou et al., "Optical clocks and relativity", *Science* 329, 1630 (2010); T. Bothwell et al., *Nature* 602, 420 (2022).
- M. Macklin, M. Müller, "Position Based Fluids", *ACM TOG* 32 (2013).

A lista completa, com a rastreabilidade de cada fonte, está em [docs/pesquisa/fontes.md](docs/pesquisa/fontes.md).

## Apêndice D — Licença

O código e a documentação são distribuídos sob **MIT OR Apache-2.0**, à escolha de quem usa: [LICENSE-MIT](LICENSE-MIT) e [LICENSE-APACHE](LICENSE-APACHE). Salvo indicação em contrário, contribuições enviadas para inclusão seguem a mesma dupla licença, sem termos adicionais.

## Apêndice E — Mapa das pastas

```text
crates/portal-core/      núcleo: física, estados, rede, corpo, aparelho, espaço-tempo (+ tests/)
crates/portal-render/    HUD, fluido PBF, óptica em cache, tela do aparelho, página do tecido
crates/portal-cli/       comandos, cenários, replay, calibração (binário portal-sim)
crates/portal-desktop/   janela winit, wgpu/WGSL, controles, servidor do tecido
config/                  perfis TOML (network, handheld, visual, adverse)
scenarios/               comandos por tick para simulate/replay
calibration/             contrato e observações sintéticas
scripts/                 bootstrap, cargo, run, check, verify-docs
docs/                    manuais, decisões, matemática (58 famílias), pesquisa e imagens
.github/                 CI, release e modelo de Pull Request
```

O estado atual do trabalho e as pendências reais ficam em [docs/CONTEXTO.md](docs/CONTEXTO.md). O índice de toda a documentação está em [docs/README.md](docs/README.md).
