# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), com versionamento semântico. O replay exige a versão exata do motor: toda versão nova invalida os manifestos de replay das anteriores.

As versões de 0.1.0 a 0.9.1 são **anteriores ao repositório Git**. O projeto foi desenvolvido sem controle de versão até 2026-12-04, e essa história não foi recriada como commits com datas falsas. As entradas abaixo foram reconstruídas a partir de [docs/CONTEXTO.md](docs/CONTEXTO.md) e dos registros em [docs/pesquisa/](docs/pesquisa/), que guardam os testes de cada entrega.

## [Não lançado]

## [0.12.0] — 2026-12-30

Replays gravados na 0.11.0 deixam de valer: o replay exige a versão exata do motor. Registro dos testes em [docs/pesquisa/portal-liquido-moldado-2026-12-30](docs/pesquisa/portal-liquido-moldado-2026-12-30/README.md).

### Adicionado
- Vários portais abertos ao mesmo tempo: um tiro novo não fecha os portais abertos, e dá para disparar até acabar o fluido.
  - `portal.max_open` (padrão 8, de 1 a 8): além desse número, o mais antigo colapsa com `portal_limit`.
  - Com a energia insuficiente para manter todos durante o passo, os mais antigos fecham primeiro (`energy_depleted`).
  - `Cancel` fecha todos. Cada portal devolve como calor o próprio campo depositado.
  - O snapshot traz `portals` (do mais antigo ao mais novo, com `id`, `stage`, `aperture`, `impact` e o par); `PortalOpened`, `PortalClosing` e `PortalClosed` trazem o `id` do disparo.
  - O corpo atravessa qualquer portal aberto e estável; na volta por uma saída compartilhada, vale o mais novo.
  - A película é absorvida em todas as bocas, e o som do colapso sai de cada uma.

- Portal moldado ao terreno (família 57), com `portal.drape = true` nos perfis do aparelho e `mobile`.
  - A marca é a seção elíptica do jato projetada ao longo do tiro: dobra da caixa para o chão, some atrás de sólidos e se alonga `1/cos θ` com a incidência, mantendo a área `A = V/h_p` (`portal.film_thickness_m`).
  - Toda face aceita, menos a face externa da parede. A caixa de teste, menor que a elipse, deixa de recusar com `surface_too_small`.
  - `portal.min_incidence_cos` (0,2) limita o alongamento rasante; `portal.drape_depth_m` (0 = `b·(1 + tan θ)`) limita o alcance ao longo do tiro.
  - Travessia por qualquer face molhada: o corpo entra onde a pegada inteira está molhada e sai pelo ponto correspondente da seção do jato, deslizando para o centro da saída se não couber. Na volta, a linha do jato acha a face de saída.
  - `impact.drape` traz a seção; a película é absorvida onde a marca molha.
  - O perfil `traversal` e o `Config` padrão continuam com a abertura plana.

- Óptica da boca líquida (família 58). A boca é desenhada como uma película livre do gel.
  - Reflexão de Fresnel s/p com interferência de Airy em 650, 550 e 450 nm, e absorção de Beer–Lambert na espessura atravessada: a boca reflete pouco de frente (~4 %) e vira espelho de lado (~90 % com `cos θ = 0,1`).
  - Ondas de flexão da película livre a partir do impacto, `c = √(2σ/(ρh))` (3,2 m/s no perfil co2), amortecidas pela viscosidade de Herschel–Bulkley.
  - Menisco na borda, com a largura do comprimento capilar.
  - Toda boca aberta (até 8) é desenhada, e a marca moldada aparece em qualquer face molhada, recortada pelos sólidos.
  - Referência na CPU em `portal_render::mouth_optics`.
- Lente da garganta de Ellis: em volta de cada boca, a luz é desviada por `α = 2K(1/ρ) − π`, das geodésicas nulas de Ellis.
  - `render.rift.lens = "ellis" | "artistic"` (padrão `ellis`).
  - `render.rift.throat_ratio` (padrão 2): semieixo da boca ÷ raio da garganta.
- `PortalView.opened_s`: o instante em que a marca de cada portal pousou.
- Medição da GPU `frame_time_with_eight_mouths` (`--ignored`): tempo do quadro com 0, 1 e 8 bocas. Na RX 580, 8 bocas a 960×640 levam ~7,2 ms com a leitura.

### Alterado
- Um disparo só é recusado com `busy` enquanto outro carrega, dispara ou voa.
- O anel neon da boca virou um brilho fraco do campo sobre o menisco, e a luz verde lançada nas superfícies em volta ficou 4× mais fraca.
- Versão 0.12.0.
- `network.wgsl` foi incorporado a `mouth.wgsl`. O tempo-limite da leitura de quadros da GPU subiu de 20 para 120 s, por causa do Vulkan em software.

## [0.11.0] — 2026-12-30

### Adicionado
- Gel com tensão de escoamento (Herschel–Bulkley): `fluid.yield_stress_pa` e `fluid.surface_tension_n_m`. Nos perfis do aparelho, a película fica parada até ~5 mm de espessura e, acima disso, escorre e pinga. Família 54.
- Quebra do jato pelo Weber do ar (Pilch–Erdman), com núcleo de Reitz e cone de Reitz–Bracco. Respingo no impacto pelo número de Mundo, válido só com `Oh<1`. Família 53.
- Mancha visível: cada gota se espalha pelo fator de Laan, e a partícula que molha uma superfície é desenhada como uma calota pousada com o próprio volume, na GPU e na referência da CPU.
- A boca aberta absorve a película da face onde abriu, dentro da fenda ou da elipse (regra de projeto).
- Portal em qualquer superfície: `portal.surfaces = "target_wall" | "any"` (padrão `target_wall`; `any` nos perfis do aparelho e da rede).
  - O chão e as faces das caixas aceitam a abertura. No chão e no topo das caixas, o eixo longo segue a direção do tiro.
  - Encaixe exato da elipse na face, com deslize em grade de 2 cm sem invadir caixas nem a parede.
  - Previsão, avaliação, telêmetro e ajuste de Newton miram o plano real da face.
  - O evento `impact` traz `surface`, `opening_normal` e `opening_up`; `last_impact` traz o mesmo.
  - Família 55.
- Travessia pelo chão: o corpo cai pela boca no chão e sai em pé pela outra, com a velocidade girada. Sair por uma boca no chão exige `v_n² ≥ 2gh`, senão `too_slow_to_rise`.
- Os shaders desenham a boca na base dela (`entry_right/up/normal`), no chão e nas caixas. Teste gráfico novo do portal no piso.
- Som sintetizado no código, sem gravações (família 56).
  - `portal_render::audio`: `Director` transforma o snapshot e os eventos em sinais sonoros; `Synth` gera estéreo determinístico.
  - Arma: gatilho, válvula, chiado do CO₂ pela massa de gás, regulador, mola e bipes. Líquido: assobio de Strouhal em voo, impacto pela energia e respingo granular. Portal: carga, abertura, zumbido, colapso e passagem. Ambiente: sala, vento, chuva, passos e pouso.
  - Espacialização: velocidade do som pela temperatura, `1/r`, pan de potência constante, atraso `r/c` e passa-baixa da distância.
  - `--audio-out arquivo.wav` grava o som do `--gpu-demo` e do `--walk-demo` sem placa de som; `--mute` e `--volume`.
  - Saída ao vivo na janela por `cpal` (dependência nova, só no `portal-desktop`), ouvida da câmera. Sem dispositivo, avisa e segue em silêncio. Na pausa ou fora de foco, o som cai para −12 dB. [Manual](docs/som.md).
  - Compilar no Linux exige os cabeçalhos do ALSA (`alsa-lib-devel` ou `libasound2-dev`); o CI os instala.

### Alterado
- Tela do aparelho: `NAO CABE AQUI` e `SUPERFICIE RECUSADA` com `surfaces="any"`; a parede-alvo sem a boca de entrada vira um sólido comum.
- Perfil de CO₂: dose de 30 ml em 12 ms (jato de ~9 mm), reservatório de 240 ml, 768 partículas por disparo e vida de 8 s. Isso dá 27,1 J por dose e 20 cargas por cartucho.
- No limite de partículas, a mais antiga já assentada dá lugar à nova, em vez de o disparo novo ser descartado.
- Raios de colisão do fluido dispensados longe dos sólidos, e espessura da película assentada atualizada a cada 8 subpassos. No disparo de CO₂ sem janela, com o dobro de partículas, a média ficou em ~1,8 ms por quadro e o pior quadro entre 19,5 e 22,3 ms.
- O replay exige a versão nova: os manifestos da 0.10.0 não são compatíveis.

Registro: [liquido-superficie-som-2026-12-29](docs/pesquisa/liquido-superficie-som-2026-12-29/README.md).

## [0.10.0] — 2026-12-29

### Corrigido
- Travamento do fluido na abertura do portal. A vizinhança do PBF é montada uma vez por subpasso, numa tabela de hash espacial sem alocação por partícula; os subpassos passaram de 1/480 s para 1/240 s; e a película assentada sai do cálculo de pressão. No disparo do perfil de CO₂, sem janela nesta máquina, a média passou de 24,73 para 1,51 ms por quadro e o pior quadro de 61,23 para 23,44 ms.
- O líquido quicava na parede e quase todo caía no chão (2 a 4 de 384 partículas ficavam na parede).

### Adicionado
- Película de molhamento: o fluido adere à face que atinge, se espalha (~5 cm), escorre pela drenagem de Nusselt para fluido de lei de potência (~1,5 cm/s) e pinga pela borda. Chave `render.liquid.adhesion`. Família 51.
- Escurecimento da superfície molhada (Lekner–Dorf), fora da boca aberta.
- Nuvem de condensação do CO₂ na boca do cano, dimensionada pela massa de gás do disparo. Família 47.
- Abertura ancorada na marca perto das bordas: `portal.slide_to_fit` e `portal.anchor_margin_m`, ligados nos perfis do aparelho e da rede. Inclui `opening_center` no evento `impact`, `last_impact.opening_center_m` e `PORTAL AJUSTADO` na tela. É uma regra de projeto (hipótese). Família 52.
- Teste de medição `liquid_perf` (`--ignored`) e testes da película, da drenagem, da vizinhança e da ancoragem.

### Alterado
- O replay exige a versão nova: os manifestos da 0.9.1 não são compatíveis.

Registro: [fluido-portal-borda-2026-12-29](docs/pesquisa/fluido-portal-borda-2026-12-29/README.md).

## [0.9.1] — 2026-12-04

Primeira versão publicada no repositório. O motor é o mesmo de 2026-10-19; a publicação acrescentou o repositório, a documentação em formato de livro e o CI.

### Publicação (2026-12-04)
- Repositório público `exotermo/garganta-de-ellis`, licença MIT OR Apache-2.0, Git Flow e commits assinadas.
- README reescrito como manual em formato de livro, `CONTRIBUTING.md` e este `CHANGELOG.md`.
- CI no GitHub Actions: formatação, Clippy, testes, suíte gráfica com Vulkan por software (lavapipe), verificador documental e build release. Workflow de release por tag.
- `scripts/verify-docs.py`: verificador documental estável e somente leitura.
  - confere âncoras `#seção` em Markdown;
  - tolerância só relativa nos exemplos numéricos;
  - contagem de famílias calculada, não fixa.
- Ordem da tabela de versões corrigida em `docs/CONTEXTO.md`.

### Adicionado no motor (2026-10-19, anterior ao repositório)
- A Terra no tecido do espaço-tempo:
  - potencial de esfera uniforme com o mesmo centro da balística central;
  - rotação;
  - relógios contra o infinito;
  - curvatura da esfera no mapa;
  - estimativa pós-newtoniana do disparo e queda da luz;
  - diferença de potencial entre as bocas (`MouthGravity`).

### Corrigido no motor
- Cancelamento numérico em diferenças do potencial da Terra: passou a usar uma forma estável.
- O verificador da entrega passou a usar tolerância só relativa. A tolerância absoluta anterior deixava passar valores pequenos sem conferi-los.

Registro: [terra-espaco-tempo-2026-10-19](docs/pesquisa/terra-espaco-tempo-2026-10-19/README.md).

## [0.9.0] — 2026-10-19 (anterior ao repositório)

### Adicionado
- `spacetime::view`:
  - campo fraco linearizado das massas da cena, com `E/c²`;
  - relógios, raio de Schwarzschild e desvio da luz;
  - garganta de Ellis: densidade de energia negativa, pressões, condição de energia nula e integral `−πc⁴b/(2G)`;
  - diagrama de imersão.
- Página web sem dependências externas, servidor SSE `--spacetime-web` e comando `spacetime` na CLI.
- Família MathML 50.

Registro: [tecido-espaco-tempo-2026-10-19](docs/pesquisa/tecido-espaco-tempo-2026-10-19/README.md).

## [0.8.1] — 2026-10-18 (anterior ao repositório)

### Adicionado
- Modelo 3D da arma: caixas orientadas no shader, empunhadura de pistola, câmara de carga e tela superior com a imagem da CLI e mipmaps.
- Câmera de inspeção (`I`).

### Alterado
- Pegada padrão `(0,10; −0,14; 0,62)` m.

Registro: [modelo-arma-2026-10-18](docs/pesquisa/modelo-arma-2026-10-18/README.md).

## [0.8.0] — 2026-10-18 (anterior ao repositório)

### Adicionado
- Dispositivo na mão:
  - `Command::Aim`;
  - tela de 300×300;
  - telêmetro 4×4;
  - ajuste de tiro por Newton;
  - nivelamento com a saída;
  - propulsão por CO₂ (Span–Wagner) ou mola;
  - comando `aim` na CLI.
- Famílias 47–49.

Registro: [dispositivo-mao-2026-10-18](docs/pesquisa/dispositivo-mao-2026-10-18/README.md).

## [0.7.3] — 2026-10-18 (anterior ao repositório)

### Alterado
- Bocas unilaterais: visão, distorção e travessia só pela frente. O verso fica opaco e sólido.

### Corrigido
- Imagem invertida ao olhar o verso do portal (deformação indevida do interior da passagem).

Registros: [verso-portal-2026-10-18](docs/pesquisa/verso-portal-2026-10-18/README.md), [unilateral-2026-10-18](docs/pesquisa/unilateral-2026-10-18/README.md).

## [0.7.2] (anterior ao repositório)

### Adicionado
- Navegação pelo mouse no desktop: caminhada por botão mantido, olhar por arrasto absoluto (sem captura, compatível com RDP), roda e disparo pelo botão do meio.

## [0.7.1] (anterior ao repositório)

### Adicionado
- Painel por toque/clique para celular e RDP, imagem vertical e alternativa por tecla lógica.

## [0.7.0] (anterior ao repositório)

### Adicionado
- Cápsula humana, câmera móvel, colisões, postura e travessia bidirecional. Famílias 44–46.

## [0.6.0] (anterior ao repositório)

### Adicionado
- Destinos locais e WGS84, poses das bocas, par conectado, plano energético e registro de energia do campo.

## [0.5.0] (anterior ao repositório)

### Adicionado
- Campo compacto de distorção externa e abertura inicial em fenda.

## [0.4.0] (anterior ao repositório)

### Adicionado
- Superfície e material do fluido na GPU, portal crescente, carga oposta, HDR e bloom.

## [0.3.0] (anterior ao repositório)

### Adicionado
- Partículas PBF visuais e referência na CPU da superfície e do material.

## [0.2.0] (anterior ao repositório)

### Adicionado
- Temperatura, atmosfera, vento e rajadas, clima, visibilidade, obstáculos, distância e envelope de disparo.

## [0.1.0] (anterior ao repositório)

### Adicionado
- Fundação em Rust:
  - CLI e configuração validada;
  - unidades, balística RK4, recursos e estados;
  - replay, HUD e óptica estática de Ellis.

[Não lançado]: https://github.com/exotermo/garganta-de-ellis/compare/v0.9.1...develop
[0.9.1]: https://github.com/exotermo/garganta-de-ellis/releases/tag/v0.9.1
