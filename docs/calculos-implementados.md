# Correspondência entre MathML e implementação

A especificação permanece em [46 pastas MathML](matematica/README.md). A tabela indica o que efetivamente existe no motor; um cálculo documentado não implica sensor, modelo completo ou desempenho homologado.

| Pasta MathML | Código | Estado e limite |
|---|---|---|
| 01 — Gravidade uniforme | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs) | Campo local em −Y; teste analítico |
| 02 — Gravidade central | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs) | Opção central, centro local em `(0,-R,0)` |
| 03 — Massa/esfera | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs), [units.rs](../crates/portal-core/src/units.rs) | Conversão mL, massa e área frontal efetivas |
| 04 — Pressão/velocidade | [physics/mod.rs](../crates/portal-core/src/physics/mod.rs) | Helper Bernoulli validado; bico/descarga não resolvidos |
| 05 — Arrasto | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs) | Velocidade relativa ao vento, guarda de passo inadequado |
| 06 — RK4 | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs) | Quatro estágios acoplados e testes de convergência |
| 07 — Referência analítica | [engine.rs](../crates/portal-core/tests/engine.rs) | Queda e lançamento analíticos usados para conferir integrador |
| 08 — Impacto | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs), [simulation.rs](../crates/portal-core/src/simulation.rs) | Cruzamento refinado, parede finita, chão e espaço para elipse |
| 09 — Reologia | [physics/mod.rs](../crates/portal-core/src/physics/mod.rs) | Função constitutiva isolada, cisalhamento positivo; não resolve deformação |
| 10 — Volume | [simulation.rs](../crates/portal-core/src/simulation.rs) | Débito único por disparo; teste de oito doses/nono recusado |
| 11 — Carga | [simulation.rs](../crates/portal-core/src/simulation.rs) | Potência líquida integrada até limiar, separado de capacidade |
| 12 — Dreno/estabilidade | [simulation.rs](../crates/portal-core/src/simulation.rs) | Primeiro evento de energia/tempo; percentual fictício |
| 13 — Elipse | [hud.rs](../crates/portal-render/src/hud.rs) | Máscara artística e teste de cabimento na parede |
| 14 — Métrica | [core optics.rs](../crates/portal-core/src/physics/optics.rs) | Geometria estática, normalizada por `b`; não formação |
| 15 — Geodésicas | [core optics.rs](../crates/portal-core/src/physics/optics.rs) | RK4, restrição nula, céus e não resolvidos |
| 16 — Câmera | [render optics.rs](../crates/portal-render/src/optics.rs) | Pinhole fixa, raios por centro do pixel |
| 17 — Mapa | [render optics.rs](../crates/portal-render/src/optics.rs) | Cache exato de direções por pixel; LUT radial/interpolação ainda não implementadas |
| 18 — Escala energética | [physics/mod.rs](../crates/portal-core/src/physics/mod.rs), [hud.rs](../crates/portal-render/src/hud.rs) | Escala positiva exibida como `E*`, sem custo físico de criação |
| 19 — Relógio | [clock.rs](../crates/portal-core/src/clock.rs) | Backlog preservado; tolerância de arredondamento de 1e-10 tick no floor |
| 20 — Orçamento gráfico | [frame.rs](../crates/portal-render/src/frame.rs), [gpu.rs](../crates/portal-desktop/src/gpu.rs) | Framebuffer e apresentação; métricas de diagnóstico, sem qualificação Atom |
| 21 — Transmissão | [MathML 21](matematica/21-transmissao-display/README.md) | Orçamento documentado; adaptador SPI/UART físico ainda não existe |
| 22 — ToF | [physics/mod.rs](../crates/portal-core/src/physics/mod.rs) | Helper ideal de distância; nenhuma amostra física ou detecção de plano |
| 23 — Incerteza | [uncertainty.rs](../crates/portal-core/src/physics/uncertainty.rs), [CLI](../crates/portal-cli/src/main.rs) | Jacobiano central, covariância e comando `predict`; entradas assumidas |
| 24 — Temporizadores | [simulation.rs](../crates/portal-core/src/simulation.rs), [math.rs](../crates/portal-core/src/math.rs) | Tempo por estado, smoothstep e colapso a partir da abertura corrente |
| 25 — Ajuste de parâmetros | [solver.rs](../crates/portal-core/src/calibration/solver.rs) | Ajuste offline de velocidade/arrasto, perda quadrática ou Huber, limites e LM; sem garantia de mínimo global |
| 26 — Avaliação da calibração | [calibration/mod.rs](../crates/portal-core/src/calibration/mod.rs) | Volume médio, erros por disparos separados, condição do Jacobiano e refinamento do passo; dados sintéticos não calibram o aparelho |
| 27 — Atmosfera | [environment.rs](../crates/portal-core/src/environment.rs) | Magnus sobre água líquida e densidade de mistura ideal; modo fixo preservado |
| 28 — Rajadas | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs) | Vento senoidal prescrito, tempo por estágio RK4 e contato/predição/calibração com o mesmo relógio |
| 29 — Sólidos e distância | [scene.rs](../crates/portal-core/src/scene.rs) | Raio, parede finita, chão, caixas e contatos refinados; sem leitura física |
| 30 — Condições de disparo | [firing.rs](../crates/portal-core/src/firing.rs), [simulation.rs](../crates/portal-core/src/simulation.rs) | Envelope configurável antes da carga e da dose; limites provisórios |
| 31 — Partículas e densidade | [liquid.rs](../crates/portal-render/src/liquid.rs) | Poly6/Spiky, densidade normalizada e vizinhança por células |
| 32 — Fluido PBF | [liquid.rs](../crates/portal-render/src/liquid.rs) | Restrições visuais, pressão artificial, coesão, XSPH e contatos; não altera o núcleo calibrável |
| 33 — Superfície | [liquid_surface.rs](../crates/portal-render/src/liquid_surface.rs) | Profundidade, espessura, filtro bilateral, normais e oclusão |
| 34 — Material líquido | [liquid_surface.rs](../crates/portal-render/src/liquid_surface.rs), [composite.wgsl](../crates/portal-desktop/src/composite.wgsl) | Fresnel/Snell, atenuação, GGX e composição; sem cáusticas ou material medido |
| 35 — Rasterização GPU | [fluid.wgsl](../crates/portal-desktop/src/fluid.wgsl), [smooth.wgsl](../crates/portal-desktop/src/smooth.wgsl) | Interseção esférica, Z32, espessura aditiva e filtro bilateral; sem compute |
| 36 — Portal dinâmico | [composite.wgsl](../crates/portal-desktop/src/composite.wgsl) | Área crescente, ondas, atlas e pulso; composição artística |
| 37 — Carga em conflito | [composite.wgsl](../crates/portal-desktop/src/composite.wgsl), [scene.wgsl](../crates/portal-desktop/src/scene.wgsl) | Fases opostas e cristas; não simula eletromagnetismo |
| 38 — Composição HDR | [bloom.wgsl](../crates/portal-desktop/src/bloom.wgsl), [post.wgsl](../crates/portal-desktop/src/post.wgsl) | Bloom, tone map, overlay e sRGB; não é exposição medida |
| 39 — Campo de distorção | [rift.rs](../crates/portal-render/src/rift.rs), [rift.wgsl](../crates/portal-desktop/src/rift.wgsl) | Potencial compacto, gradiente analítico e suporte; efeito visual, não gravidade dinâmica |
| 40 — Abertura da fenda | [rift.wgsl](../crates/portal-desktop/src/rift.wgsl), [composite.wgsl](../crates/portal-desktop/src/composite.wgsl) | Corte estreito, profundidade e franjas; separada do cabimento/área física |
| 41 — WGS84 e navegação | [geodesy.rs](../crates/portal-core/src/geodesy.rs) | ECEF e referencial E/U/N fixo, distância de corda; sem GPS real |
| 42 — Par de portais | [network.rs](../crates/portal-core/src/network.rs) | Isometria bidirecional, poses e abertura conjunta; corpo e câmera usam essa transformação |
| 43 — Energia e fases | [network.rs](../crates/portal-core/src/network.rs), [simulation.rs](../crates/portal-core/src/simulation.rs) | Orçamento fictício, perdas, ledger e ganho gráfico; sem criação de energia ou cálculo de wormhole real |
| 44 — Corpo e folga | [player.rs](../crates/portal-core/src/player.rs) | Cápsula vertical, caixa/chão e contenção elíptica conservadora |
| 45 — Locomoção | [player.rs](../crates/portal-core/src/player.rs), [controls.rs](../crates/portal-desktop/src/controls.rs) | Passo fixo, movimento, salto, postura e câmera |
| 46 — Travessia corporal | [player.rs](../crates/portal-core/src/player.rs), [mouth.wgsl](../crates/portal-desktop/src/mouth.wgsl) | Passagem bidirecional e transporte de velocidade/olhar, sem dinâmica relativística |
| 47 — Propulsão por CO₂ | [propulsion.rs](../crates/portal-core/src/propulsion.rs), [simulation.rs](../crates/portal-core/src/simulation.rs) | Vapor saturado (Span–Wagner), regulador, Bernoulli com `C_d`, gás ideal e recuo; isotérmico, não calibrado |
| 48 — Propulsão por mola | [propulsion.rs](../crates/portal-core/src/propulsion.rs) | Hooke com eficiência configurada e recuo |
| 49 — Dispositivo na mão | [handheld.rs](../crates/portal-core/src/handheld.rs), [device_display.rs](../crates/portal-render/src/device_display.rs) | Pose de pegada, telêmetro multizona, nivelamento com a saída, Newton em elevação/azimute e rumo; sensor ideal |
| 50 — Tecido do espaço-tempo | [spacetime.rs](../crates/portal-core/src/spacetime.rs), [spacetime.html](../crates/portal-render/src/spacetime.html), [spacetime_web.rs](../crates/portal-desktop/src/spacetime_web.rs) | Potencial de campo fraco com E/c², raio de Schwarzschild, desvio da luz, ritmo de relógios, ρc² e pressões do Ellis, integral −πc⁴b/(2G), embedding |
| 51 — Película e molhamento | [liquid.rs](../crates/portal-render/src/liquid.rs), [composite.wgsl](../crates/portal-desktop/src/composite.wgsl) | Contato que molha a face, drenagem de Nusselt para lei de potência, relaxação viscosa, assentamento e escurecimento de Lekner–Dorf; visual, reologia não calibrada |
| 52 — Ancoragem na borda | [ballistics.rs](../crates/portal-core/src/physics/ballistics.rs), [firing.rs](../crates/portal-core/src/firing.rs), [simulation.rs](../crates/portal-core/src/simulation.rs) | Centro da abertura limitado à parede e marca dentro da elipse reduzida pela margem; regra de projeto |
| 53 — Jato e respingo | [liquid.rs](../crates/portal-render/src/liquid.rs), [fluid.wgsl](../crates/portal-desktop/src/fluid.wgsl) | Quebra de Pilch–Erdman e núcleo de Reitz, cone de Reitz–Bracco, respingo de Mundo com limite `Oh<1`, espalhamento de Laan e calota pousada; visual |
| 54 — Película com escoamento | [liquid.rs](../crates/portal-render/src/liquid.rs) | Drenagem de Herschel–Bulkley, espessura local, relaxação e absorção da película pela abertura (regra de projeto) |
| 55 — Portal em qualquer superfície | [opening.rs](../crates/portal-core/src/opening.rs), [player.rs](../crates/portal-core/src/player.rs) | Orientação e encaixe exato da elipse na face, deslize em grade, queda pela boca no chão e subida `v_n² ≥ 2gh` (regra de projeto) |
| 56 — Som sintetizado | [audio.rs](../crates/portal-render/src/audio.rs) | Velocidade do som pela temperatura, `1/r`, pan de potência constante, atraso `r/c`, passa-baixa da distância, assobio de Strouhal, nível do impacto e síntese dos sons |
| 57 — Portal moldado | [drape.rs](../crates/portal-core/src/drape.rs), [player.rs](../crates/portal-core/src/player.rs) | Seção do jato pela dose e pela incidência, marca projetada com oclusão, travessia por qualquer face molhada e volta pela linha do jato |
| 58 — Óptica da boca líquida | [mouth_optics.rs](../crates/portal-render/src/mouth_optics.rs), [mouth.wgsl](../crates/portal-desktop/src/mouth.wgsl) | Película de Airy com Fresnel s/p em RGB, Beer–Lambert, ondas de flexão amortecidas por Herschel–Bulkley, menisco e deflexão de Ellis `2K(1/ρ) − π` em volta das bocas |

## Extensões que não são resultados físicos

O céu procedural, paletas, animações e escala da elipse são escolhas visuais. O diagnóstico de apresentação e o teste do grafo GPU verificam pixels e efeitos, sem estabelecer física experimental. O campo de incerteza não incorpora automaticamente erro de modelo, sensor ou calibração.

A correspondência é um índice técnico; hipóteses e unidades continuam nas pastas individuais e em [modelos físicos](modelos-fisicos.md).
