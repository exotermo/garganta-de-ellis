# Contexto para continuar o portal-sim

Atualizado em **2026-12-30**. Versão do motor: **0.12.0**, conforme [Cargo.toml](../Cargo.toml). Este documento resume decisões e estado do trabalho para uma nova sessão; não é uma transcrição completa da conversa.

## O que o usuário quer construir

Um simulador de um dispositivo portátil que dispara fluido energizado e abre uma fenda com entrada e saída. A visão de produto é escolher um destino como em um GPS, calcular o orçamento de energia do dispositivo e mostrar o fluido, a carga em conflito, o disparo, a distorção do ambiente e a passagem de uma pessoa. A metáfora usada foi um tecido/camisa dobrado, conectando regiões antes distantes.

O usuário escolheu **Rust** no lugar de Python e pediu pesquisa, documentação contínua e equações MathML em pastas próprias. É desenvolvedor full stack e não tinha experiência prévia com Rust/C++/Vulkan/OpenGL. Prefere implementação concreta a sucessivas confirmações de etapas já autorizadas.

A criação física de um wormhole não foi demonstrada nem implementada. A interface de navegação usa coordenadas calculadas, mas não recebe GPS de hardware. O orçamento do campo e seu vínculo com a distorção são regras fictícias configuráveis; não estimativas físicas validadas. Os dois canais de fase armazenam energia positiva e as perdas/liberação são contabilizadas como calor, sem solver térmico ou mecanismo de energia negativa.

## Estado atual e continuidade imediata

O motor já está implementado. **Não reiniciar a implementação do zero.** O último recurso é **vários portais, portal moldado ao terreno e boca líquida (0.12.0)**. O usuário compilou a 0.11.0 e mandou capturas: de perto o portal parecia irreal, não parecia líquido nem interagia com o terreno, a caixa de teste recusava o tiro, e só dava para ter um portal por vez. Nas respostas, escolheu vários portais juntos, travessia por qualquer parte, tamanho pelo ângulo e pelo volume, e os quatro itens de luz (Fresnel, refração e absorção; ondas capilares; lente da garganta por raio; anel neon atenuado). Agora cada tiro abre um portal novo, até 8 ou até acabar o fluido. Com `portal.drape=true`, a marca é a seção do jato projetada sobre a cena: dobra da caixa para o chão, se alonga com a incidência e mantém a área da dose, e o corpo atravessa por qualquer face molhada. A boca é uma película fina do gel (Fresnel e Airy em RGB, ondas de película livre, menisco), e a luz em volta é desviada pela deflexão de Ellis ([registro](pesquisa/portal-liquido-moldado-2026-12-30/README.md)). Antes veio **líquido realista, portal em qualquer superfície e som (0.11.0)**. Depois da 0.10.0, o usuário relatou que os travamentos pararam, mas que o líquido não parecia real (impacto sem respingo, pouca quantidade, jato fino), que não dava para atirar no chão e que não havia som. Agora o jato se fragmenta, respinga e deixa mancha; o gel para na parede até ~5 mm e escorre acima disso; a dose de CO₂ é de 30 ml. Com `portal.surfaces="any"`, o chão e as caixas aceitam a abertura, e o corpo cai pela boca no chão. Todo o som é sintetizado no código e espacializado pela câmera ([registro](pesquisa/liquido-superficie-som-2026-12-29/README.md)). Antes veio **fluido na superfície e portal perto das bordas (0.10.0)**. O usuário gravou a tela e relatou que a abertura do portal travava com Vulkan, que a animação do fluido devia melhorar e que perto de quinas o disparo era bloqueado. A causa do travamento era o fluido na CPU. O fluido agora molha a superfície e escorre como película; a parede molhada escurece; o CO₂ deixa uma nuvem na boca; e a abertura desliza para dentro da parede ([registro](pesquisa/fluido-portal-borda-2026-12-29/README.md)). Antes veio a **Terra no tecido do espaço-tempo (0.9.1)**. O usuário apontou que a 0.9.0 desconsiderava a deformação do próprio planeta. Agora a página tem o poço da Terra, a curvatura da esfera sob a cena, relógios contra o infinito com rotação, as correções pós-newtonianas do disparo e a diferença de potencial entre as bocas ([registro](pesquisa/terra-espaco-tempo-2026-10-19/README.md)). Antes veio a página do **tecido do espaço-tempo (0.9.0)**. `--spacetime-web` serve uma página ao vivo que mostra o campo fraco das massas reais (corpo, arma, dose, com E/c²), os relógios e a garganta de Ellis exigida pelas equações de Einstein ([manual](tecido-espaco-tempo.md), [registro](pesquisa/tecido-espaco-tempo-2026-10-19/README.md)). Antes veio o **modelo 3D da arma (0.8.1)**: empunhadura de pistola, corpo quadrado e tela inclinada no topo com a mesma tela da CLI, mais a câmera de inspeção `I` ([registro](pesquisa/modelo-arma-2026-10-18/README.md)). Antes dele veio o **dispositivo na mão (0.8.0)**: o aparelho segue a câmera, mira na cruz e mostra uma tela de 300×300 com telêmetro, ajuste, energia real do disparo (CO₂ ou mola), campo fictício e rumo; a CLI tem `aim`. [Manual](dispositivo-mao.md) e [registro](pesquisa/dispositivo-mao-2026-10-18/README.md). Antes disso vieram mouse no desktop (0.7.2) e bocas unilaterais (0.7.3). Na retomada de 2026-10-18, o usuário abriu a janela no PC e forneceu uma gravação de BETA, relatando imagem invertida ao olhar o verso. Foi reproduzida e corrigida uma deformação indevida do interior da passagem; a distorção externa agora preserva a perspectiva interna. Em seguida o verso foi fechado (0.7.3, bocas unilaterais). O próximo passo é reabrir o desktop e conferir as duas mudanças na sessão real. [Registro, comparação e testes](pesquisa/verso-portal-2026-10-18/README.md).

O usuário acessou o ambiente por RDP no celular: WASD não funcionava nesse acesso, motivando botões clicáveis. Depois passou a acessar pelo PC e pediu movimentação com mouse. A causa específica da falha de teclado no cliente RDP não foi medida. Foi adicionado fallback para eventos sem código físico, além de controles independentes do teclado.

Foi apresentada ao usuário a escolha entre manter visão/passagem pelas duas faces ou fechar o verso. O usuário escolheu a combinação: **bocas unilaterais** (0.7.3). A frente mostra destino, garganta e distorção e permite ida e volta; o verso mostra a parede comum e bloqueia o corpo (`back_face`). Testes de núcleo, checagem completa e os 5 gráficos passaram em llvmpipe; falta conferir na janela real. [Registro da regra unilateral](pesquisa/unilateral-2026-10-18/README.md). **Medições/calibração física e homologação no aparelho alvo foram adiadas para o final.** Testar o software no PC pessoal não equivale a essa etapa física.

Na retomada de **2026-10-18**, foram identificados Fedora 44/KDE, x86_64, sessão Wayland e uma Radeon RX 580 2048SP no PCI, com driver de kernel `amdgpu`. O ambiente de execução do agente não expõe `/dev/dri` e não conseguiu conectar à sessão gráfica. A enumeração Vulkan sem janela mostrou apenas llvmpipe/Mesa 26.1.4. Isso não confirma qual adaptador o aplicativo usará no terminal normal do PC. Na inspeção inicial, o bootstrap local parou em falha de DNS antes de instalar Rust e deixou compilação/testes pendentes naquele momento. Consulte o [registro e roteiro dessa inspeção](pesquisa/retomada-pc-2026-10-18/README.md). As evidências das entregas anteriores continuam pertencendo ao ambiente de origem.

**Atualização após o teste do usuário:** `.tools/`, dependências e `target/` já estão disponíveis, com Cargo 1.99.1. A checagem completa offline foi executada e passou nesta máquina. O aplicativo também enumerou llvmpipe/Mesa 26.1.4, LLVM 22.1.8, Vulkan, tipo CPU, no ambiente restrito do agente. A falha de bootstrap acima pertence à inspeção inicial; os resultados atuais estão no registro da correção. O adaptador efetivo da janela do usuário ainda não foi registrado.

## O que foi entregue

| Marco | Funcionalidade | Referência |
|---|---|---|
| Fundação Rust | CLI, configuração validada, unidades, balística RK4, recursos, estados, replay, HUD e óptica estática de Ellis | [Manual do motor](motor-rust.md) |
| 0.2.0 | Temperatura, atmosfera, vento/rajadas, clima, visibilidade, obstáculos, distância e envelope de disparo | [Ambiente](ambiente-e-disparo.md) |
| 0.3.0 | Partículas PBF visuais e referência CPU da superfície/material | [Fluidos](renderizacao-fluidos.md) |
| 0.4.0 | Superfície/material na GPU, portal crescente, carga oposta, HDR e bloom | [GPU](renderizacao-gpu.md) |
| 0.5.0 | Campo compacto de distorção externa e abertura inicial em fenda | [Fenda](fenda-espaco-tempo.md) |
| 0.6.0 | Destinos locais/WGS84, poses das bocas, par conectado, plano energético e ledger | [Navegação](navegacao-e-portais.md) |
| 0.7.0 | Cápsula humana, câmera móvel, colisões, postura e travessia bidirecional | [Movimentação](movimentacao-e-travessia.md) |
| 0.7.1 | Painel por toque/clique, imagem vertical e fallback de tecla lógica | [Mobile/RDP](controles-mobile.md) |
| 0.7.2 | Caminhada por botão mantido, olhar por arrasto absoluto, roda e disparo pelo meio | [Mouse desktop](controles-mouse.md) |
| 0.7.3 | Bocas unilaterais: visão, distorção e travessia só pela frente; verso opaco e sólido | [Regra unilateral](pesquisa/unilateral-2026-10-18/README.md) |
| 0.8.0 | Dispositivo na mão: `Command::Aim`, tela 300×300, telêmetro 4×4, ajuste por Newton, nivelamento com a saída, propulsão CO₂/mola, CLI `aim` | [Dispositivo na mão](dispositivo-mao.md) |
| 0.8.1 | Modelo 3D da arma (caixas orientadas no shader), tela superior com a imagem da CLI e mipmaps, câmera de inspeção `I`, pegada padrão `(0,10; −0,14; 0,62)` | [Dispositivo na mão](dispositivo-mao.md#modelo-3d-081) |
| 0.9.0 | Tecido do espaço-tempo: `spacetime::view` (campo fraco linearizado, relógios, Ellis ρc²/pressões/energia, embedding), página HTML sem dependências, servidor SSE `--spacetime-web`, CLI `spacetime` | [Tecido do espaço-tempo](tecido-espaco-tempo.md) |
| 0.9.1 | Terra no tecido: `earth_potential` com centro (0,−R,0) igual ao da balística central, `earth_potential_difference` estável, rotação, relógios contra o infinito, ε_PN e queda da luz, `MouthGravity` (ΔΦ, deriva, m·ΔΦ) e camada azul na página | [Tecido do espaço-tempo](tecido-espaco-tempo.md) |
| 0.10.0 | Fluido: vizinhança uma vez por subpasso em hash espacial, 1/240 s, película com molhamento/drenagem/assentamento, parede molhada e nuvem de CO₂. Portal: `slide_to_fit`/`anchor_margin_m`, `opening_center` no impacto, `PORTAL AJUSTADO` | [Fluidos](renderizacao-fluidos.md), [aparelho](dispositivo-mao.md) |
| 0.12.0 | Vários portais (`portal.max_open`, `Detached`, orçamento por passo, `Snapshot.portals`/`PortalView`). Marca moldada (`drape.rs`, `portal.drape`, `film_thickness_m`, `min_incidence_cos`, `drape_depth_m`) e travessia por qualquer face molhada. Boca líquida (`mouth_optics.rs`, `mouth.wgsl`, `render.rift.lens`/`throat_ratio`) | [Travessia](movimentacao-e-travessia.md), [fenda](fenda-espaco-tempo.md), famílias 57 e 58 |
| 0.11.0 | Líquido: quebra do jato, respingo, mancha (calota pousada), Herschel–Bulkley, dose de 30 ml, absorção pela boca. Portal: `portal.surfaces`, `opening.rs`, travessia pelo chão, `too_slow_to_rise`, base da boca nos shaders. Som: `portal_render::audio`, cpal no desktop, `--audio-out`/`--mute`/`--volume` | [Fluidos](renderizacao-fluidos.md), [travessia](movimentacao-e-travessia.md), [som](som.md) |

A calibração offline está disponível, mas foi validada com observações **sintéticas**, sem demonstrar precisão experimental. O catálogo tem **58 famílias MathML**, com [índice](matematica/README.md), [visualizador XHTML](matematica/index.xhtml) e [mapeamento para o código](calculos-implementados.md).

## Arquitetura e arquivos para localizar mudanças

| Pacote | Responsabilidade e arquivos principais |
|---|---|
| `portal-core` | `config.rs`, `simulation.rs`, `domain.rs`, `physics/`, `calibration/`, `environment.rs`, `scene.rs`, `firing.rs` |
| `portal-core` — rede/corpo | `geodesy.rs` converte WGS84; `network.rs` define poses, transformação e orçamento; `player.rs` move a cápsula; `drape.rs` define a marca moldada |
| `portal-core` — aparelho | `handheld.rs` (pose, scan, ajuste, rumo) e `propulsion.rs` (fixa, CO₂, mola); `Simulation::refresh_device` aplica pose e velocidade à configuração efetiva |
| `portal-render` | `liquid.rs` faz PBF; `liquid_surface.rs` é a referência CPU; `hud.rs` e `frame.rs` compõem imagens/texto; `rift.rs` é a referência `f64` da distorção artística; `mouth_optics.rs` é a referência da boca líquida e da lente de Ellis |
| `portal-render` — mobile | `touch.rs` compartilha layout, desenho e geometria de clique |
| `portal-render` — aparelho | `device_display.rs` desenha a tela de 300×300; `Renderer::observe` copia a pose do snapshot |
| `portal-cli` | `main.rs`, comandos de diagnóstico, execução, exportação e replay; `calibration.rs` e `fluid_demo.rs` |
| `portal-desktop` | `main.rs` liga janela/entrada; `controls.rs` trata teclas e toque; `mouse_navigation.rs` trata navegação desktop |
| `portal-desktop` — GPU | `effects.rs`, `gpu.rs`, shaders `scene.wgsl`, `fluid.wgsl`, `rift.wgsl`, `mouth.wgsl` (bocas, película, vista do par e lente de Ellis; absorveu o `network.wgsl` na 0.12.0), `composite.wgsl`, filtros e pós-processamento |

O núcleo físico não depende de janela/GPU nem de relógio real. Usa `f64`, SI e passo fixo padrão de 1/240 s. A dose balística efetiva e o fluido PBF visual são modelos separados; partículas não modificam silenciosamente a predição calibrável ou debitam outra dose.

O renderer recebe todos os ticks/eventos por `Renderer::observe`. O desktop envia instâncias e uniformes, calcula a superfície/material e compõe efeitos na GPU. A CLI mantém a referência CPU. Não há Vulkan direto ou engine ECS geral. `unsafe` é proibido. wgpu **30.0.1** e winit **0.30.13** estão resolvidos no lockfile; toolchain fixada em **Rust 1.99.1**, edition 2024.

### Rede e passagem

- `Mouth::map_point` e `map_direction` aplicam uma transformação rígida reversível, com rotação local `diag(-1,1,-1)`. Corpo, velocidade, olhar e raios usam essa identificação.
- Destinos são índices iniciados em zero: no catálogo de demonstração, 0 é ALPHA, 1 BETA e 2 GAMMA. GAMMA está sem confirmação e é bloqueado; os outros valores são âncoras sintéticas, não medições remotas.
- Em `demo.toml`, BETA é um exemplo WGS84; em `traversal.toml`/`mobile.toml`, BETA é uma âncora local com saída girada em 90°. Não confundir os dois perfis.
- A passagem corporal exige par em `STABLE`, abertura completa, bocas verticais, corpo inteiro dentro da elipse e saída livre. A contenção elíptica usa uma aproximação conservadora da cápsula.
- O corpo de teste tem 1,75 m, raio 0,22 m, olhos a 1,62 m e massa 75 kg. São parâmetros de avatar, não medidas antropométricas ou validação biomecânica.
- O perfil de travessia usa abertura de 1,40 × 2,80 m e centro remoto alinhado ao impacto previsto. O perfil antigo de 0,90 × 1,90 m não comporta esse corpo em pé junto ao chão; não contornar essa restrição desabilitando colisões.
- Entrada e saída mostram a mesma geometria estática através de uma passagem de raios. A sala procedural da versão 0.6.0 foi substituída. Não há recursão entre portais nem transporte de partículas/objetos gerais.
- Desde 0.7.3 cada boca é unilateral: `Player::gate` recusa aproximação pelo verso (`MovementBlock::BackFace`), `try_move` só cruza com `d0>0`, `rift.wgsl` só deforma raios que atingem a frente e `composite.wgsl` não desenha o destino pelo verso. A chegada fica na frente da outra boca, permitindo volta imediata. Família MathML 46 e 39 atualizadas.
- Antes disso, em 2026-10-18, `rift.wgsl` passou a preservar o raio original no interior do par e a recusar raios externos deformados que amostrariam novamente a abertura. Isso remove dobras/inversões da imagem remota sem mudar `Mouth::map_point/map_direction` ou `Player`. A regra foi acrescentada à família MathML 39 e ao visualizador; `gpu.rs` ganhou um teste gráfico das quatro vistas com saída girada em 90°.
### Tecido do espaço-tempo (0.9.0)

- `portal-core/src/spacetime.rs` é uma consulta pura sobre `Config`, `Snapshot` e `Player`, sem efeito na simulação. Ela calcula:
  - as fontes de campo fraco, como esferas uniformes com `M=m+E/c²`: corpo, arma (com o capacitor), dose em voo (com `field_ledger.stored_j`) e campo na abertura depois do impacto;
  - os relógios contra o chão: `gh/c²+Φ_o/c²−v²/2c²`;
  - as gargantas de Ellis com `b=render.throat_radius_m·√aperture`, para `OPENING`/`STABLE`/`COLLAPSING`;
  - a grade de 64×64 com bordas fixas pela configuração base (`map_bounds`);
  - o zoom de 32×32 do disparo.
- Decisão: a densidade negativa da garganta é mostrada como **exigência** das equações de Einstein, nunca como algo que o projeto produz. O campo fictício aparece como fração dessa exigência (~10⁻³⁹).
- A página (`portal-render/src/spacetime.html`) não tem física própria: escala log relativa para o campo fraco, metros reais para o funil e escala linear no zoom. Ela não usa CDN. O servidor (`portal-desktop/src/spacetime_web.rs`) usa só `std::net`, escuta em `127.0.0.1:8787` por padrão e é somente leitura. `0.0.0.0` fica só para rede confiável.
- 0.9.1: a Terra entrou como fonte. A balística já é o limite newtoniano de g₀₀. Decisão: **não** acrescentar termos pós-newtonianos à trajetória do núcleo, porque são ~10⁻¹⁰ m e quebrariam replays sem efeito mensurável. A estimativa fica no painel.
- 0.9.1: as diferenças de `Φ_T` usam a forma estável, porque subtrair valores de ~6×10⁷ J/kg perde ~10⁻⁴ de precisão relativa.
- **Pendência real:** a travessia transporta o corpo de forma rígida e não cobra `m·ΔΦ` entre bocas em potenciais diferentes. A página só calcula esse valor.
- O desktop publica a 10 Hz com `self.config` (configuração base), não com a efetiva, para o mapa não seguir a arma.

### Fluido na superfície e bordas (0.10.0)

- `LiquidSystem::step` (`portal-render/src/liquid.rs`): `Neighbors::build` uma vez antes das iterações e uma depois, só para partículas acordadas. A ordem das vizinhas é a mesma da versão por células, verificada por teste unitário. As partículas com `film` ficam no plano da face e drenam por `FilmFlow`. As `settled` não entram na pressão e acordam quando uma vizinha está comprimida. Os critérios de assentamento (`0,02 m/s`, `ρ≤1,02`) foram necessários: só pela velocidade, a película colapsava em 8 mm.
- `render.liquid.adhesion` (padrão `true`) é ignorado no tanque do `fluid-demo`, que empoça em volume como antes.
- O desktop: `composite.wgsl` escurece a superfície (Lekner–Dorf) onde há fluido a menos de 2 cm, exceto dentro da elipse da boca, e desenha `co2_cloud` (idade em `environment.w`, `r₀` em `resources.w`, calculados em `effects.rs` a partir de `gas_used_kg` do plano do disparo).
- O núcleo: `Wall::opening_center` decide o centro da abertura. `Impact.opening_center_m` e `EventKind::Impact.opening_center` levam esse centro à rede, ao snapshot, ao `firing::assess`, ao `handheld` e ao `spacetime`. Com `slide_to_fit=false` (padrão de `Config`), o comportamento antigo é idêntico. Os perfis do aparelho e da rede ligam a regra.
- **Decisões:** o jato continua contínuo, porque `Oh≈360`. Não há passo adaptativo nem orçamento por relógio de parede, para manter o determinismo. A abertura exige a marca dentro da elipse, porque a película (~2,7 cm de raio) é pequena demais para ancorar a borda nela.

### Vários portais, marca moldada e boca líquida (0.12.0)

- **Vários portais** (`simulation.rs`):
  - `Detached` guarda o ciclo de cada portal antigo; a máquina de estados principal serve o tiro mais novo;
  - `enforce_limit` fecha o mais antigo além de `portal.max_open` (`portal_limit`);
  - `advance_detached` faz o orçamento por passo: sem energia para todos, fecham os mais antigos (`energy_depleted`);
  - `PortalView` tem `id`, `stage`, `opened_s`, `aperture`, `impact` e `pair`; os eventos são ordenados por tempo e renumerados.
- **Marca moldada** (`drape.rs`, família 57):
  - `Drape::new` calcula a seção do jato pela dose e pela incidência, e `covers` aplica a elipse, `n·d < 0`, a profundidade `D` e a oclusão;
  - em `player.rs`, `face_open`, `drape_entry` (desliza para o centro da saída por bissecção) e `drape_return` (linha do jato);
  - `opening.rs` aceita qualquer face, menos a externa da parede.
- **Boca líquida** (família 58):
  - `effects.rs::mouth_uniforms` envia até 8 bocas, com 9 vetores cada, mais 2 de cabeçalho (`UNIFORM_VECTORS = 29 + 64 + 2 + 72`);
  - `scene.wgsl` separa `world_hit` (sem o aparelho), usado na oclusão da marca;
  - `mouth.wgsl` tem `mouth_wets`, `mouth_membrane` (Airy, Beer–Lambert, ondas, menisco, brilho fraco), `mouth_connected_view`, `mouth_exit_view` e `ellis_ray`;
  - `composite.wgsl::scene_color` desenha a boca mais nova por cima em parede, chão e caixas;
  - `RiftRay` ganhou `origin`.
- **Decisões:**
  - ondas de película livre `c = √(2σ/(ρh))` no lugar da dispersão de águas profundas do plano: a boca não tem volume embaixo;
  - o raio da garganta é livre (`throat_ratio = 2`); com a garganta do tamanho da boca, a imagem se dobrava em cópias;
  - α é emendado ao interior rígido entre `r = 1` e `1,6`, para a imagem concordar com a travessia;
  - o `Config` padrão e o perfil `traversal` continuam planos; `rift.toml` fica na lente artística;
  - o replay da 0.11.0 deixa de valer (versão exata).

### Líquido, superfícies e som (0.11.0)

- **Líquido** (`portal-render/src/liquid.rs`):
  - `Rheology` reúne `μ` de Herschel–Bulkley, Ohnesorge, Mundo, Laan, núcleo de Reitz e cone de Reitz–Bracco;
  - a quebra acontece em `step`, por grupo de `DROPLET_PARCELS = 6`;
  - respingo e molhamento acontecem no laço final de velocidades;
  - `Fluid::splat` devolve a calota pousada que a GPU desenha (idade negativa) e a referência da CPU;
  - `absorb_into_opening` remove a película da face da boca dentro da fenda ou da elipse.
- **Superfícies** (`portal-core/src/opening.rs`):
  - `accepts`, `frame` (normal e eixo longo; no chão, segue o tiro) e `opening` (a parede-alvo segue a família 52; as outras faces usam o teste afim elipse × polígono com deslize em grade de 2 cm);
  - `predict_impact_at` (ballistics), `firing::assess`, `handheld::scan` e o Newton usam a face mirada;
  - `Impact` ganhou `surface`, `opening_normal`, `opening_up` e `mouth()`.
- **Travessia** (`player.rs`):
  - `floor_open` abre o chão onde a pegada cabe na boca estável;
  - `map_body` mapeia o centro e mantém o corpo em pé;
  - `Role::Solid` torna a parede comum quando a entrada está fora dela;
  - `TooSlowToRise` aplica `v_n² < 2gh` no `gate`, só para quem se move para dentro da boca.
  - Uma boca na face de uma caixa não é atravessável (a caixa continua sólida).
- **Shaders (até a 0.11.0; ver 0.12.0 abaixo):** `entry_right`, `entry_up` e `entry_normal` (`UNIFORM_VECTORS = 29 + 64`). `right` segue a convenção da parede (`−Mouth::right`); `network.wgsl` usa `-entry_right`.
- **Som:**
  - `portal_render::audio` tem `Director` (cues e ambiência), `Synth` (estéreo determinístico) e `wav_bytes`;
  - `portal-desktop/src/audio.rs` tem `Track` (ticks → amostras) e `Speaker` (cpal, fila com 50 ms de preparo e no máximo 250 ms);
  - `App::play_tick` toca a cada tick e, na pausa, com o tempo real, mais baixo.
- **Decisões:**
  - `Config` padrão continua com `target_wall`, para os replays antigos;
  - a busca em grade troca otimização exata por um resultado simples e determinístico;
  - o som fica fora do núcleo;
  - o atraso `r/c` vale só no início do som.

### Dispositivo na mão (0.8.0)

- O desktop calcula `handheld::grip_pose` a partir da câmera e envia `Command::Aim { emitter_m, sight }` quando a pose muda. A visada converge no ponto sólido sob a cruz. Sem `handheld.enabled` (ou `--handheld`), o emissor fica fixo, como antes.
- `Simulation::config()` agora é a configuração **efetiva**: `world.emitter_m` é o bocal, `world.aim` é o cano (corrigido pelo ajuste), e `fluid.muzzle_speed_m_s` vem da propulsão em `co2`/`spring`. Perfis antigos ficam idênticos bit a bit.
- O ajuste resolve elevação e azimute por Newton até o impacto cair no alvo (tolerância de 2 mm). Com rede ativa e `level_with_exit=true`, o alvo é deslocado até a altura do centro da saída. Isso foi necessário: mirando na altura dos olhos, o corpo não cabe na abertura.
- O CO₂ é isotérmico e usa gás ideal, com saturação de Span–Wagner. É debitado por `propellant_used`; abaixo de `min_gauge_pa` o disparo é recusado com `propellant_depleted`. A energia real (≈14 J) é separada do campo fictício (MJ).
- O portal continua abrindo só na parede alvo configurada. Obstáculos e chão são detectados, mas não aceitos.
- 0.8.1: `scene.wgsl::device_hit` substituiu a esfera e o cilindro por uma arma de caixas orientadas (materiais 4 câmara, 5 metal, 7 polímero e 8 tela). `composite.wgsl` amostra a textura da tela no binding 4 (o amostrador passou para o 5), com nível de mip calculado sem derivadas. `Effects::set_device_screen` recebe `Renderer::device_frame`. O uniforme ganhou o vetor `device`, e são 26+64 vetores. A orientação da arma usa a vertical do mundo, não a câmera. `I` (`inspect_device`) troca só a câmera da GPU. A pegada padrão e a de `co2.toml` mudaram para `(0,10; −0,14; 0,62)`.

## Como executar depois da transferência

Siga [TRANSFERENCIA.md](TRANSFERENCIA.md) para preparar o sistema. Os comandos Bash abaixo foram usados no Linux anterior; o guia também contém a forma de usar Cargo no Windows.

```bash
# Desktop pelo mouse — último modo solicitado
bash scripts/run.sh desktop --config config/network/traversal.toml --mouse-controls --backend vulkan

# Teclado/câmera em primeira pessoa
bash scripts/run.sh desktop --config config/network/traversal.toml --backend vulkan

# Botões por toque/clique para celular ou RDP
bash scripts/run.sh desktop --config config/network/mobile.toml --touch-controls --backend vulkan

# Plano do primeiro destino; consulta sem consumir recursos
bash scripts/run.sh plan --config config/network/demo.toml --destination 0
```

No modo mouse: segurar esquerdo caminha, soltar para, arrastar com direito olha, roda avança/recua brevemente, clique da roda ou Enter dispara. Aguarde `STABLE` para atravessar. Esc para; feche pelo X. WASD e as outras teclas continuam disponíveis. No modo mobile, um toque na direção mantém a caminhada até outro comando ou PARAR; o painel é diferente do modo mouse mantido. Os modos são alternativos e não devem ser habilitados juntos.

## Verificações e limites das evidências

- **0.12.0, PC pessoal, 2026-12-30:**
  - A checagem completa passou, com **139 testes**.
  - Passaram os **8 gráficos** (Vulkan de fallback) e o teste de dispositivo de som.
  - O verificador deu `errors: []`, com 58 famílias e 180 exemplos.
  - **Quadro da GPU na RX 580 (RADV), 960×640, com leitura:** 0 bocas em 3,9 ms, 1 boca em 5,6 ms e 8 bocas em 7,2 ms de média (pior quadro de 7,8 ms).
  - **Quadros da RX 580 sem janela:** a marca dobrada na caixa durante a abertura e estável, com a lente de Ellis.
  - O `alsa-lib-devel` agora está instalado (1.2.16.1), e o desktop compila sem o arquivo provisório.
  - Nada foi ouvido, e a janela não foi aberta.
  - [Registro](pesquisa/portal-liquido-moldado-2026-12-30/README.md).
- **0.11.0, PC pessoal, 2026-12-29/30:**
  - A checagem completa passou, com **123 testes** e 9 ignorados.
  - Passaram os **7 gráficos** e o teste de dispositivo de som (saída padrão a 48 kHz, volume zero).
  - O verificador deu `errors: []`, com 56 famílias e 159 exemplos.
  - **Fluido:** média de 1,8 ms e pior quadro de 19,5 a 22,3 ms, com 768 partículas, em voo e no impacto.
  - **Quadros da RX 580 (RADV) sem janela:** fluido e portal no chão.
  - **WAV:** do `gpu-demo` e do `walk-demo` (`passed: true`).
  - **ALSA:** o `alsa-lib-devel` não estava instalado. A compilação local usou um `alsa.pc` temporário fora do repositório, apontando para a `libasound.so.2` de execução. O CI, com `libasound2-dev`, passou.
  - Nada foi ouvido, e a janela não foi aberta.
  - [Registro](pesquisa/liquido-superficie-som-2026-12-29/README.md).
- **0.10.0, PC pessoal, 2026-12-29:** a checagem completa passou, com **105 testes** (6 novos) e 7 ignorados. Os **6 gráficos** passaram no adaptador de fallback (llvmpipe). O verificador estável deu `errors: []`, com 52 famílias e 129 exemplos. Medição do fluido em release sem janela: média de 24,73 → 1,51 ms por quadro, pior quadro de 61,23 → 23,44 ms. A `--gpu-demo` da 0.9.1 e da 0.10.0 rodou na **Radeon RX 580 (RADV)** sem janela: é a primeira vez que o agente enumera a GPU física neste PC. A CLI `aim` perto da borda passou de `surface_too_small` a `portal_adjusted`. Sem janela, RDP, celular ou o PC do vídeo. [Registro](pesquisa/fluido-portal-borda-2026-12-29/README.md).
- **0.9.1, PC pessoal, 2026-10-19:** ver o [registro](pesquisa/terra-espaco-tempo-2026-10-19/README.md). A suíte gráfica não foi repetida, porque a entrega não muda shaders nem o desktop.
- **0.9.0, PC pessoal, 2026-10-19:** a checagem completa passou, com **96 testes automáticos** (9 novos: 7 do núcleo, 1 da página, 1 do servidor HTTP/SSE). Também passaram os **6 gráficos** (llvmpipe), o build release, a CLI `spacetime` em três estados com capturas da página no Firefox sem janela, e o verificador próprio, com 50 famílias. A página ao vivo foi conferida no Firefox sem janela, contra o servidor Rust real com estados alternados por um teste temporário que foi removido depois. Sem janela do desktop, Radeon, RDP ou celular. [Registro](pesquisa/tecido-espaco-tempo-2026-10-19/README.md).
- **0.8.1, PC pessoal, 2026-10-18:** a checagem completa passou, com **87 testes automáticos**, e os **6 gráficos** explícitos também (llvmpipe). O teste gráfico do aparelho agora cobre a tela superior e a câmera de inspeção. O build release passou, e o verificador próprio da entrega, com 49 famílias, também. Sem janela, Radeon ou RDP. [Registro](pesquisa/modelo-arma-2026-10-18/README.md). Nesta entrega, o verificador da 0.8.0 foi rodado por engano e sobrescreveu o próprio resultado. O arquivo foi regerado pelo mesmo script sobre o estado documental da 0.8.0, reconstruído numa cópia temporária, e voltou com `errors: []`.
- **0.8.0, PC pessoal, 2026-10-18:** formatação, Clippy, **87 testes automáticos** e **6 gráficos** explícitos (llvmpipe) passaram. CLI `aim` em release, cenário com `aim` e replay idêntico, e verificador documental com 49 famílias também passaram. Sem janela, Radeon, RDP ou hardware. [Registro](pesquisa/dispositivo-mao-2026-10-18/README.md). Os scripts `verify-docs.py` antigos **gravam** na própria pasta histórica; ao rodá-los em 2026-10-18, quatro registros foram sobrescritos e depois restaurados do `portal-sim-v0.7.2.zip`. Para verificar, use o script da entrega atual.
- **0.7.3 (bocas unilaterais):** checagem com 74 testes e 5 gráficos. [Registro](pesquisa/unilateral-2026-10-18/README.md).
- **Correção visual local em 0.7.2, PC pessoal, 2026-10-18:** formatação, Clippy, 72 testes automáticos, cinco testes gráficos explícitos com llvmpipe/Mesa 26.1.4 e build release do desktop passaram. O novo teste gráfico reproduziu a falha antes da mudança e passou depois. Registros separados em [verso do portal](pesquisa/verso-portal-2026-10-18/README.md); a correção ainda precisa de reteste interativo pelo usuário.
- **0.7.2:** 72 testes automáticos passaram; formatação, Clippy com avisos como erros, build release e Rustdoc passaram. Quatro testes novos de mouse incluem ida e volta real pelo controlador corporal. [Resumo](pesquisa/mouse/summary.json), [checagens](pesquisa/mouse/checks.txt), [build](pesquisa/mouse/build.txt), [Rustdoc](pesquisa/mouse/rustdoc.txt).
- **0.7.1:** os quatro testes gráficos explícitos passaram com **Vulkan por software**, llvmpipe/Mesa 25.3.6/LLVM 21.1.8. A demonstração mobile produziu 19 quadros em 640×960, repetíveis sem avanço físico, e duas travessias. [Resumo](pesquisa/mobile/summary.json).
- Na entrega original de 0.7.2, a suíte gráfica não foi repetida: aquela atualização mudou entrada e texto do HUD, sem mudar shaders, passes ou layout de GPU. Na retomada de 2026-10-18, os quatro testes existentes foram executados e passaram com Vulkan por software; há agora um quinto teste para a perspectiva interna, que falhou antes da correção e passou depois.
- Uma sequência anterior verificou o ciclo de 70 s e o replay do dispositivo. Relatórios de versões antigas são evidência histórica, não novos testes da versão atual.
- A gravação enviada pelo usuário confirma uso da janela no PC, movimento e travessias no perfil BETA antes da correção visual. A versão corrigida ainda precisa ser conferida nessa janela; os testes do agente são sem janela e não homologam FPS, GPU física ou integração com o aparelho alvo.
- O GLES disponível no ambiente anterior recusou os alvos float necessários aos efeitos. Vulkan por software passou. `--cpu-renderer` existe para a apresentação de referência, mas é incompatível com o personagem/travessia em primeira pessoa.
- Windows/macOS não foram homologados. O Cargo habilita Vulkan/GLES; Metal e DX12 não estão habilitados. Não presumir um backend nativo adicional apenas por mudar de SO.

Os diretórios `docs/pesquisa/` incluem logs e resumos por entrega, e `docs/imagens/` preserva demonstrações. Não reescrever esses registros para fazer parecer que a máquina nova já foi validada. Logs podem mencionar o caminho da máquina anterior; use caminhos relativos do checkout novo para trabalhar.

## Pendências para a próxima sessão

1. Pedir ao usuário que abra a 0.12.0 na janela real (`config/handheld/co2.toml`, Vulkan). Conferir:
   - vários tiros seguidos, com vários portais abertos, até acabar o fluido;
   - um tiro na caixa de teste, com a marca dobrando para o chão, e a travessia pela face molhada e de volta;
   - a película: reflexo fraco de frente, espelho de lado, ondas após o impacto e o menisco;
   - a lente de Ellis em volta (ajustar `render.rift.throat_ratio` se ficar forte ou fraca demais).
   - Da 0.11.0, conferir ainda:
     - o som do disparo, do impacto, do portal e dos passos, com o volume e a redução na pausa ou fora de foco;
     - o respingo e a mancha na parede;
     - um tiro no chão e a queda pela boca;
     - a recusa `too_slow_to_rise` ao voltar andando;
     - pelo RDP, a mensagem de "sem som".
2. Pedir ao usuário para repetir a gravação da 0.10.0 na janela real (`config/handheld/co2.toml`, Vulkan): conferir se o travamento na abertura sumiu, a película na parede, a nuvem de CO₂ e um disparo perto de uma borda (`PORTAL AJUSTADO`). Registrar o adaptador selecionado na janela; em 2026-12-29 a enumeração sem janela já encontrou a RX 580 (RADV).
3. Abrir `bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan --spacetime-web` e `http://127.0.0.1:8787/` lado a lado. Conferir a página ao vivo durante carga, voo, abertura e travessia. Conferir na janela real a mira pela cruz, a arma 3D com a tela no topo, a câmera `I`, a cópia da tela (`H`), o disparo da mão, o nivelamento e a travessia. Ajustar `grip_offset_m` se a arma ficar grande, pequena ou cortada. Conferir também a regra unilateral da 0.7.3.
4. Completar a conferência interativa de mouse/teclado, colisões, ida/volta, pausa/perda de foco, seguindo o [roteiro do PC](pesquisa/retomada-pc-2026-10-18/README.md). A gravação inicial não cobre todos esses critérios. A preparação Rust e os 72 testes automáticos já foram concluídos nesta máquina.
5. Se houver incompatibilidade, corrigir o problema concreto preservando os modos existentes e os contratos do núcleo. Não trocar de linguagem ou refazer o renderer sem necessidade demonstrada.
6. Depois da retomada, escolher a próxima evolução com o usuário. Continuam fora do escopo entregue: portal em face inclinada ou no teto, marca com a curva da queda entre faces, anel de Einstein completo e imagens de ordem superior na lente, polarização e cáusticas na boca, reverberação/oclusão/Doppler/HRTF no som e comparação dos timbres com gravações, película com espessura variável e filetes, tensão superficial medida do gel, ruído/resolução de sensor, resfriamento do CO₂, animação de recuo, mão/braço segurando a arma, cobrança de m·ΔΦ na travessia entre bocas, Terra achatada/marés, ondas gravitacionais/propagação retardada e solução conjunta campo fraco + garganta, corpo humano articulado, escadas/rampas gerais, cena recursiva, importação da trilha corporal pelo CLI, GPS real, firmware, medições físicas e formação física de wormhole.

## Repositório público (desde 2026-12-04)

O projeto foi publicado como [exotermo/garganta-de-ellis](https://github.com/exotermo/garganta-de-ellis), com licença MIT OR Apache-2.0. As regras do repositório estão em [CONTRIBUTING.md](../CONTRIBUTING.md):

- **Branches (Git Flow):**
  - `main` só recebe versões lançadas, com tag `vX.Y.Z` assinada;
  - `develop` integra o trabalho;
  - o trabalho novo vai em `feature/*`, `release/*` e `hotfix/*`.
- **Commits:** todas são assinadas com a chave SSH da conta `exotermo` (`gpg.format=ssh`, configuração local do repositório) e e-mail `noreply` do GitHub, para não expor o endereço pessoal.
- **CI:** `.github/workflows/ci.yml` roda formatação, Clippy, testes, a suíte gráfica com Vulkan por software (lavapipe), o verificador documental e o build release. `release.yml` publica os binários Linux a cada tag. Vulkan por software no CI **não** substitui teste em GPU física, janela, RDP ou hardware.
- **Verificação documental:** use `python3 -I scripts/verify-docs.py`, que só lê a árvore. Os `verify-docs.py` das pastas `docs/pesquisa/` pertencem às suas entregas e gravam nelas; não os rode.
- **Histórico:** a história anterior ao repositório (0.1 → 0.9.1) não foi recriada como commits com datas falsas. Ela está no [CHANGELOG](../CHANGELOG.md) e no capítulo "História" do [README](../README.md).

## Transferência e estado do Git (antes da publicação)

Na origem, em 2026-10-18, **não havia commit** e o trabalho estava todo como arquivos não rastreados. Não confiar em `git clone`, `git archive` ou envio de commits para transportar esse estado. O pacote de transferência é uma cópia dos arquivos de trabalho, sem histórico Git. Nenhum commit foi criado nesta preparação.

Na inspeção do PC pessoal, `git status` também não encontrou um repositório utilizável no ambiente exposto ao agente. A preparação inicial alterou apenas este contexto e os registros em `docs/pesquisa/retomada-pc-2026-10-18/`. Após o relato visual, a correção mudou `rift.wgsl`, acrescentou um teste em `gpu.rs` e atualizou a documentação correspondente, com evidências novas em `docs/pesquisa/verso-portal-2026-10-18/`. Não houve mudança de versão, dependência, driver, configuração global, núcleo ou perfis de uso.

`AGENTS.md` e este documento acompanham a pasta/ZIP; a conversa e o estado particular do Codex não acompanham. `.codex/` e `.agents/` locais estavam vazias. Não é necessário copiar `~/.codex` para continuar a implementação; faça a autenticação do Codex no PC pessoal e abra a raiz extraída.

### Texto para iniciar a nova sessão

> Leia AGENTS.md, docs/CONTEXTO.md e docs/TRANSFERENCIA.md. Estou continuando o portal-sim 0.7.2 no meu PC pessoal. Preserve a implementação existente em Rust e a distinção entre modelos físicos e regras fictícias. Primeiro confira o ambiente desta máquina, prepare e execute as verificações adequadas e me ajude a testar o modo mouse e a travessia. Mantenha as medições no aparelho alvo para a última etapa. Atualize o contexto com os resultados reais desta retomada.
