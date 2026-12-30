# Renderização de partículas e fluidos

O motor Rust **0.3.0** acrescenta um solver visual de fluido por partículas e uma superfície contínua com material dielétrico. Há emissão de uma dose, gotas separadas, interação entre partículas e contatos com chão, parede e caixas. O material combina transparência, reflexão, refração aproximada, absorção por espessura e brilho especular.

Este manual descreve a referência CPU introduzida em 0.3.0. Desde **0.4.0**, a janela usa [superfície e composição GPU](renderizacao-gpu.md); solver, configuração e CLI de referência permanecem disponíveis. A visão de partículas do desktop mostra normais sem suavização.

Esta entrega melhora o movimento e a aparência do líquido. O solver visual fica em `portal-render` e **não substitui a balística calibrável nem altera impacto, energia ou dose no núcleo**. Seus coeficientes de viscosidade/coerência não foram medidos no fluido do projeto.

## Experimentar

```bash
# Bancada de fluido: 512 partículas, 24 PNGs, comparação por partículas e relatório
bash scripts/run.sh fluid-demo --output output/fluids/meu-teste

# Inspeção do disparo em câmera lenta, com a câmera perto do impacto
bash scripts/run.sh desktop --config config/visual/liquid.toml --fluid-view --time-scale 0.1 --no-optics

# Quadro isolado da dose chegando à parede, sem abrir janela
bash scripts/run.sh render --config config/visual/liquid.toml --at 0.12 --no-optics --output output/previews/meu-fluido.png
```

O perfil de inspeção começa com **10 MJ já carregados**, para que Espaço lance a dose imediatamente. Seus parâmetros físicos omitidos usam os padrões Rust: ele é uma configuração independente, não uma sobreposição automática à candidata de calibração. A câmera enquadra a região do impacto; a maior parte do voo ocorre fora desse enquadramento.

| Controle | Comportamento |
|---|---|
| Espaço | Acionar o dispositivo, respeitando o envelope |
| F | Alternar HUD, superfície de líquido e partículas |
| − | Alternar tempo normal e 0,1× |
| = | Alternar tempo normal e 10× |
| P | Pausar/retomar, inclusive partículas e emissão |
| R | Reiniciar núcleo e efeitos visuais |
| S | Salvar o quadro atual |

`--time-scale` aceita 0,05 a 10. A escala altera o avanço do relógio, preservando os ticks físicos e a frequência de subpassos por segundo simulado. `--no-optics` dispensa o cálculo do mapa de Ellis; não desliga o líquido.

![Fluido PBF renderizado pelo motor](imagens/fluido-pbf.gif)

## Solver visual

As referências são os kernels de [Müller et al., 2003](https://matthias-research.github.io/pages/publications/sca03.pdf) e a estrutura de restrições de densidade de [Macklin e Müller, 2013](https://matthias-research.github.io/pages/publications/pbf_sig_preprint.pdf). A variante implementada estima densidade normalizada com Poly6, aproxima gradientes com Spiky, corrige compressão e mistura velocidades com XSPH.

Cada subpasso aplica forças externas, prevê posições, busca vizinhos por células, executa as iterações Jacobi de densidade/pressão artificial/coesão, projeta contatos e recupera velocidades. A busca usa 27 células adjacentes e ordem de visita fixa. O solver inclui regularização e limite de correção por iteração para conter instabilidade; não implementa vorticidade confinada ou condições de fronteira com partículas fantasmas.

A aceleração externa reutiliza a gravidade e a resposta ao vento/arrasto do **corpo efetivo configurado**. Ela não representa coeficientes aerodinâmicos calibrados de cada gota. O avanço visual de partículas usa integração semi-implícita e restrições; o RK4 temporal de predição permanece no núcleo. A deformação visual não retroalimenta seu ponto de impacto.

Na dose, cada partícula recebe volume nominal `shot_ml×10⁻⁶/particles_per_shot`. O jato é distribuído ao longo de `discharge_s`; o raio de saída ilustrativo vem de volume, velocidade e duração. As posições de nascimento usam balística até o fim do subpasso; depois entram na interação de partículas. Esse perfil de emissão não é uma solução de escoamento dentro do bico.

O evento `shot_fired` é a única origem de partículas do dispositivo. Uma rejeição antes de disparar não emite líquido. A dose é debitada uma vez pelo núcleo; as partículas não fazem débitos adicionais. Cancelar uma trajetória já lançada não remove magicamente o efeito emitido; o tempo de vida e o reset controlam sua permanência visual.

Equações e limites: [31 — kernels](matematica/31-particulas-kernels/README.md) e [32 — PBF](matematica/32-fluido-pbf/README.md). Código: [liquid.rs](../crates/portal-render/src/liquid.rs).

### Película na superfície e desempenho (0.10.0)

- **Molhamento.** A partícula que toca o chão, a parede-alvo ou um obstáculo passa a molhar essa face. Ela fica presa ao plano, escorre pela drenagem de uma película de lei de potência (~1,5 cm/s na parede vertical) e só sai da face pela borda, de onde cai livre. Antes, o líquido quicava, escorregava e acabava no chão. O tanque do `fluid-demo` mantém o contato antigo, para empoçar em volume. Chave: `render.liquid.adhesion` (padrão `true`).
- **Assentamento.** A película espalhada, lenta e sem compressão fica assentada: escorre com a drenagem e serve de fronteira para o líquido que chega, sem entrar no cálculo de pressão.
- **Vizinhança.** É montada uma vez por subpasso, numa tabela de hash espacial com ordenação por contagem e sem alocação por partícula, e reaproveitada para a densidade e a viscosidade. Os subpassos passaram de 1/480 s para 1/240 s.
- **Parede molhada.** O compositor escurece a superfície sob a película pelo modelo de Lekner e Dorf, mas não dentro da boca aberta.

Detalhes e números: [família 51](matematica/51-pelicula-molhamento/README.md) e [registro da entrega](pesquisa/fluido-portal-borda-2026-12-29/README.md).

### Jato, respingo e gel com tensão de escoamento (0.11.0)

- **Gel.** `fluid.yield_stress_pa` (padrão 0) torna o fluido Herschel–Bulkley; `fluid.surface_tension_n_m` entra nos critérios de quebra e de respingo. Os perfis do aparelho usam `τ_y=60 Pa`, `K=6`, `n=0,45`; o CO₂ dispara 30 ml em 12 ms.
- **Quebra do jato.** O jato se quebra quando o Weber do ar passa do crítico de Pilch–Erdman. O núcleo intacto vai até ~2,8 m; depois, gotas de 6 partículas abrem um cone de ~1,6°.
- **Respingo.** Pelo número de Mundo, válido só com `Oh<1`, até 35 % das gotas ricocheteiam baixo; o resto molha a superfície.
- **Mancha.** Cada gota se espalha pelo fator de Laan. A partícula na superfície é desenhada como uma calota pousada, com o próprio volume, cortada pela superfície (na GPU e no renderer de referência).
- **Película.** Ela fica parada abaixo de `δ_c=τ_y/(ρg)≈5 mm`, escorre acima disso e se empilha até 3 partículas. Na boca aberta, é absorvida dentro da fenda ou da elipse.
- **Vida e limite.** `lifetime_s=8` nos perfis do aparelho. No limite de partículas, a mais antiga já assentada dá lugar à nova.

Equações: [família 53](matematica/53-jato-respingo/README.md) e [família 54](matematica/54-pelicula-escoamento/README.md).

## Superfície e iluminação

A renderização usa profundidade frontal de splats esféricos, espessura ponderada pelo volume nominal, filtro bilateral e normais reconstruídas. Essa organização é descrita por [Simon Green, NVIDIA, 2010](https://developer.download.nvidia.com/presentations/2010/gdc/Direct3D_Effects.pdf). A implementação atual é isotrópica e não reconstrói uma malha volumétrica.

O material aplica Fresnel dielétrico, direção de Snell, atenuação exponencial por caminho e brilho GGX com máscara aproximada. Referências de óptica: [PBRT — reflexão/transmissão](https://www.pbr-book.org/4ed/Reflection_Models/Specular_Reflection_and_Transmission) e [transmitância](https://www.pbr-book.org/4ed/Volume_Scattering/Transmittance). A imagem refratada é uma amostra deslocada do fundo, não rastreamento completo de múltiplas interfaces. Reflexos usam ambiente procedural; sombras de contato são projetadas e aproximadas. Não há cáusticas, espuma física, iluminação global ou traçado de raios completo do fluido.

O teste de profundidade impede que partículas atrás de um sólido apareçam na frente dele. O filtro não expande a silhueta para pixels vazios. O piso reduz contraste em regiões distantes para limitar serrilhado, e caixas recebem iluminação direcional. A composição trabalha em cor linear, aplica compressão tonal e codifica sRGB antes de exportar um framebuffer opaco.

Em 320×240, gotas de uma dose de 15 mL podem ser subpixel. Usamos cobertura mínima de 0,8 pixel e um raio de superfície maior que o de colisão como aproximações visuais explícitas. O perfil de inspeção usa 640×480 e câmera próxima para observar a dose; a bancada amplia o volume e não pretende representar os mesmos 15 mL.

Equações: [33 — superfície](matematica/33-superficie-fluido/README.md) e [34 — material](matematica/34-optica-fluido/README.md). Código: [liquid_surface.rs](../crates/portal-render/src/liquid_surface.rs).

## Configuração

Os parâmetros ficam em `[render.liquid]`, com defaults validados:

| Campo | Padrão e efeito |
|---|---|
| `enabled` | `true`; permite emissão e solver visual |
| `view` | `hud`, `surface` ou `particles`; padrão `hud` |
| `max_particles` | 1024; orçamento entre 16 e 2048 |
| `particles_per_shot` | 256; entre 16 e o orçamento |
| `solver_iterations` | 4; entre 1 e 8 |
| `discharge_s` | 0,035 s; distribuição visual de emissão, entre 0,005 e 0,2 s |
| `lifetime_s` | 2,5 s de idade simulada; entre 0,1 e 10 s |
| `viscosity` | 0,025; mistura XSPH adimensional, entre 0 e 0,1 |
| `cohesion` | 0,004; atração visual adimensional, entre 0 e 0,05 |
| `surface_radius_factor` | 0,95×espaçamento; entre 0,6 e 1,5 |
| `smoothing_passes` | 3; entre 0 e 6 passagens bilaterais 9×9 |
| `index_of_refraction` | 1,333; entre 1 e 2,5, relativo ao ar |
| `absorption_m_inv` | `(8;1;3)` m⁻¹ no perfil principal; entre 0 e 200 por canal |
| `roughness` | 0,13; entre 0,04 e 1, controla o brilho |
| `camera_position_m`, `camera_target_m` | Câmera de inspeção da cena, no referencial do mundo |
| `fov_y_degrees` | 48°; entre 10 e 120° |

O [perfil de inspeção](../config/visual/liquid.toml) usa 384 partículas por dose, câmera macro e absorção `(150;8;60) m⁻¹` para visualizar líquido colorido. Esses índices ópticos/coeficientes são ilustrativos, sem identificação experimental. Não se converte automaticamente a reologia do núcleo em `viscosity` ou `cohesion` visuais.

Quando o orçamento se esgota, partículas novas são descartadas e contabilizadas em `budget_dropped`; não há redistribuição escondida do seu volume visual. `expired` registra remoção por idade. Portanto, volume de partículas ativas não é o volume físico armazenado ou o total que já saiu do dispositivo. Use o estado do núcleo para contabilidade.

## Integração com tick, HUD e wgpu

Quem usar `Renderer` precisa chamar `observe(snapshot, events)` em **todo tick**, mesmo sem salvar/apresentar um quadro. Chamadas repetidas para o mesmo tick não reemitem partículas. Saltos de ticks são recusados; reset deve chamar `reset_effects`. A CLI e o laço desktop já fazem essa integração. `render(snapshot, paused)` apenas desenha o estado visual recebido, sem avançá-lo.

Os intervalos são subdivididos em passos de aproximadamente até `1/480 s`; um pequeno ajuste numérico evita criar um subpasso extra por arredondamento. Pause congela o relógio, e redesenhar o mesmo estado não altera o movimento. O teste compara estados e imagens com frequências diferentes de desenho.

O HUD preserva seu layout de 320×240 e incorpora o cenário de líquido na área central. `surface` e `particles` usam todo o framebuffer para inspeção. A óptica/abertura artística de Ellis continua no HUD; a vista ampliada do líquido não é um novo renderer de portal relativístico 3D.

O solver e o material desta referência são CPU. Na versão 0.4.0, a janela substitui a composição CPU por passes raster WGSL de profundidade, espessura, superfície, material e efeitos; não usa compute. O solver continua CPU. Consulte [renderização GPU](renderizacao-gpu.md). A homologação no aparelho fica ao final; não há promessa de 30 FPS no Atom ou em qualquer configuração/resolução.

## Bancada e arquivos

`fluid-demo` cria uma bancada independente: um bloco de partículas cai e se espalha sobre piso e quatro bordas sólidas. Ela define câmera, ar sem arrasto e tempo de vida de 10 s para observar o solver. O bloco padrão usa espaçamento de 0,018 m e volume nominal total de **2,985984 L**. Partículas podem passar acima das bordas baixas e atingir o piso exterior; não há sumidouro de fluido.

Limites de execução: 16–1024 partículas, 0,05–2 s de simulação, 2–90 quadros, largura 160–960 e altura 120–720. Cada execução exige uma pasta nova. As saídas incluem:

- `surface-0000.png` até o último quadro: sequência materializada com tempos simulados conhecidos.
- `particles-final.png`: o mesmo estado final sem suavização de superfície.
- `particles-final.csv`: posição, velocidade e idade de cada partícula final.
- `report.json`: configuração resolvida, contagem, expirações/descarte, densidade estimada atual e pico, subpassos, cobertura em pixels e custo incluindo exportação.

O GIF publicado foi apenas empacotado a partir dos PNGs do motor com FFmpeg; FFmpeg não participa do runtime Rust. PNGs e CSV continuam disponíveis sem essa ferramenta. O replay do núcleo verifica estado/eventos, não uma assinatura dos quadros do líquido; a independência visual em relação ao FPS é verificada separadamente pelos testes.

## Validação e limites

O [resultado da entrega](resultado-fluidos.md) registra execução, imagens e **43 testes aprovados**. Eles verificam redução de compressão, simetria simples, contatos, limites ópticos, oclusão, ciclo de vida, frequência de desenho e workflow CLI.

O modelo não está calibrado hidrodinamicamente: não resolve pressão/temperatura no bico, ruptura real de jato (para este gel, a estimativa de Weber nem prevê ruptura antes do alvo; ver a [família 51](matematica/51-pelicula-molhamento/README.md)), reologia não newtoniana no volume (só na drenagem da película), termodinâmica, vorticidade confinada, espuma ou tensão superficial física. Restrições, bordas e limites de correção também podem dissipar energia ou introduzir erro de densidade. A imagem continua dependente de resolução e câmera. O próximo trabalho físico depende de observações reais; a medição no aparelho permanece para o fim.
