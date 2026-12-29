# Manual do motor Rust

## Instalação e build

Esta implementação usa Rust 1.99.1, fixado em [rust-toolchain.toml](../rust-toolchain.toml), e o [workspace](../Cargo.toml) com quatro pacotes. As versões resolvidas estão em [Cargo.lock](../Cargo.lock). O bootstrap Linux x86_64 baixa o instalador oficial por HTTPS e usa `.tools/cargo`/`.tools/rustup`, sem alterar o perfil do usuário. Esse diretório é ignorado pelo Git.

```bash
bash scripts/bootstrap-rust.sh
bash scripts/cargo.sh build --locked --release --workspace
```

Com Rust global, usar os mesmos scripts ou `cargo` diretamente. `scripts/cargo.sh` seleciona o ambiente local quando ele existe. A compilação usa até dois jobs, configurados em `.cargo/config.toml`; `CARGO_BUILD_JOBS=1` reduz concorrência em máquinas com pouca RAM. Não usar `target-cpu=native` para distribuir um build do notebook ao Atom.

A versão inicial tem backends Vulkan/GLES e janela Linux X11/Wayland compilados. Isso não significa que a unidade Atom ou outros sistemas operacionais estejam homologados. Instalação e diagnóstico do sistema estão em [hardware](hardware-e-drivers.md).

## Comandos da CLI

Executar `bash scripts/run.sh <comando>` ou `cargo run --release -p portal-cli -- <comando>`.

| Comando | Resultado |
|---|---|
| `check` | Validação, configuração, massa/área efetivas e escala energética |
| `simulate --seconds 70 --output output/runs/nome` | Ticks offline, CSV, eventos, replay e PNGs |
| `render --at 5 --output output/previews/portal.png` | Quadro do ciclo disparado no tick zero |
| `predict --speed-sigma 1 --angle-sigma-degrees 0.5` | Ponto de impacto, voo, Jacobiano e covariância assumida |
| `replay output/runs/nome/run.json` | Reexecução e comparação com resultados gravados |
| `benchmark --ticks 100000` | Custo do núcleo na máquina atual, sem renderer/GPU |

`--config caminho.toml` é global na CLI. Na janela, é argumento próprio de `portal-desktop`. `simulate` e `render` aceitam `--no-optics`. `simulate --frame-every N` exporta a cada N ticks; zero desabilita a sequência, preservando previews selecionados.

Tempo solicitado é convertido em número inteiro de ticks completos. A CLI limita execuções a 10 milhões de ticks, cenários a 10 mil comandos e eventos acumulados a 100 mil. Configuração impõe limites finitos para resolução, integração e grandezas físicas. Esses limites são de operação/validação, não intervalos de calibração experimental.

O benchmark reinicia os recursos depois de esgotar o reservatório, evitando medir apenas recusas de gatilho. Percentis usam até 200 mil amostras de ticks. Duração total inclui snapshots/controle do harness; os tempos de tick amostrados medem `step` mais o custo da leitura do relógio. O resultado não mede FPS de HUD nem desempenho no Atom.

## Janela e controles

```bash
bash scripts/run.sh desktop --backend auto
```

Espaço dispara; Tab seleciona destino; C cancela; P pausa; R reinicia; = alterna 1×/10×; S salva PNG; Esc encerra. Comandos repetidos pelo teclado são ignorados; fila de entrada limitada a 128 entradas. Seleção de destino e disparo ocupado geram recusa estruturada pelo núcleo.

Ao pausar ou minimizar, o cenário deixa de acompanhar o tempo de parede. Ticks já concluídos permanecem; o acumulador da UI é reiniciado nessas ações explícitas. A janela não tenta recuperar o período minimizado como tempo de voo. O modo offline nunca depende do relógio de parede.

A janela apresenta o framebuffer por triângulo e shader WGSL, com amostragem nearest e letterbox para preservar a proporção. O HUD é composto em 320×240 e pode ser escalado para a resolução de saída configurada. A balística e a óptica são calculadas na CPU nesta versão; a GPU faz a apresentação. Não há compute ou aceleração de ray tracing necessária.

Redimensionamento com dimensão zero é suspenso. Superfície desatualizada é reconfigurada, superfície perdida é recriada e erros irrecuperáveis encerram a aplicação. O tratamento está implementado; a validação manual de janela/driver no Atom permanece pendente.

## Diagnóstico GPU sem janela

```bash
bash scripts/run.sh desktop --list-adapters --backend vulkan
bash scripts/run.sh desktop --gpu-probe --backend vulkan --fallback --output output/previews/gpu-probe.png
```

A listagem informa GPU, driver, backend, features, limites e capacidades. O probe cria um device sem features extras, apresenta o framebuffer em textura fora da tela, faz readback e aceita diferença máxima de um nível por canal de 8 bits. Exporta PNG e JSON. Readback é exclusivo do diagnóstico, não do loop normal da janela.

Um adaptador `Cpu`, lavapipe ou llvmpipe demonstra execução por software, não aceleração no hardware alvo. O probe não testa apresentação em monitor, resize, latência, temperatura ou barramento do TFT.

## Núcleo e eventos

[Simulation](../crates/portal-core/src/simulation.rs) recebe configuração validada e comandos; `step` avança um tick fixo e devolve os eventos daquele intervalo. `snapshot` retorna dados próprios serializáveis. Nenhuma dessas operações lê teclado, GPU, arquivos ou relógio externo.

Tick 1 representa `[0,h]`. Eventos de comando ocorrem no início do intervalo; carga, impacto e temporizadores podem transicionar em instantes internos. `FIRING` não impõe uma duração artificial: debita uma dose e o custo e cria o projétil uma única vez. Os eventos preservam tick, sequência global crescente e tempo simulado.

Energia é integrada somente em CHARGING e drenada somente em STABLE, além dos custos instantâneos. Atingir capacidade e atingir limiar são conceitos diferentes. Energia esgotada ganha empate com o limite temporal. O colapso por cancelamento durante abertura parte da abertura visual corrente, sem saltar para uma elipse completa.

Eventos incluem `state_changed`, `command_rejected`, `destination_selected`, `shot_fired`, `fluid_low`, `impact`, `shot_missed`, `portal_opened`, `portal_closing` e `portal_closed`. O evento `impact` traz também `opening_center`, o centro da abertura ancorada na marca (diferente da posição quando ela deslizou para caber; `null` quando não cabe). Os motivos são enums, incluindo `surface_too_small`, `ground_impact`, `flight_expired` e `numerical_instability`.

## Configuração ativa

[default.toml](../config/default.toml) é o esquema 1. Campos desconhecidos são recusados e campos omitidos herdam defaults. Para reprodutibilidade, os runs gravam a configuração completa resolvida. O texto de configuração original também fica no manifesto.

| Seção | Responsabilidade |
|---|---|
| `simulation` | Passo fixo e duração máxima de voo |
| `earth` | Gravidade uniforme/central, parâmetros planetários, ar e vento |
| `fluid` | Volume, densidade, velocidade, arrasto e lei reológica |
| `device` | Capacidade, energia inicial, limiar, fonte, eficiência, perdas e custos fictícios |
| `portal` | Dimensões artísticas, temporizadores e nomes de destinos |
| `world` | Emissor, mira, parede finita e altura do chão |
| `render` | Framebuffer, FPS de apresentação, mapa óptico, geometria e integração de raios |

As grandezas usam SI, exceto campos explicitamente terminados em `_ml` ou `_degrees`. Vetores TOML usam `{ x=..., y=..., z=... }`. Mira e normal são normalizadas; vetores degenerados são recusados. Referencial: +X direita, +Y cima, +Z frente.

O modo central posiciona o centro planetário em `(0,-R,0)` no referencial local, usando massa/raio aproximados. Ele não usa `gravity_m_s2`; por isso não é idêntico ao campo uniforme. As propriedades reológicas não modificam arbitrariamente o arrasto: são funções constitutivas separadas.

## Integração, geometria e proteção numérica

RK4 resolve posição/velocidade acopladas. A colisão verifica cruzamento de plano e refina o instante por bisseção com subintegração a partir do estado inicial do tick. Chão anterior à parede encerra o voo. A parede é finita e a elipse precisa caber por inteiro em sua base local.

A detecção depende de cruzamento com mudança de sinal; uma tangência exata e múltiplos cruzamentos no mesmo passo exigem refinamento adicional. Um guard conservador recusa passo com escala de arrasto excessiva (`beta*(|v-w|+g*h)*h > 0,5`), em vez de interpretar divergência numérica como impacto. Não é uma prova geral de estabilidade: os testes de convergência continuam necessários.

A predição usa a mesma integração e evento de impacto. A sensibilidade perturba velocidade, pitch e yaw locais; a covariância usa entradas independentes assumidas e aproximação linear. Tangência, ausência de impacto e parâmetros inválidos retornam erro. O helper genérico exige covariância positiva semidefinida do chamador; verifica finitude, simetria e diagonal, sem decomposição espectral.

## Óptica e cache

Cada pixel óptico é integrado na métrica estática de Ellis, normalizada pelo raio da garganta. O renderer guarda direção de saída e céu para reutilizar em cada quadro. A câmera é fixa na configuração; outra configuração requer um novo renderer/mapa.

No caminho óptico CPU descrito aqui não há LUT radial interpolada ou câmera interativa; a câmera GPU móvel é descrita na seção 0.7.0. O mapa 96×96 padrão é reaproveitado na máscara artística e ampliado por nearest. Os céus são procedurais, sem assets externos ou representação de destinos reais. Trocar destino troca sua paleta; não recalcula a geometria.

Raios sem término no orçamento, entradas inválidas ou residual excessivo são identificados; pixels não resolvidos aparecem em magenta. Estatísticas expõem contagens, passos e residual máximo. `ray_step` é um passo espacial adimensional, não segundos. O limite distante aproxima um céu assintótico; a tolerância requer teste específico de convergência.

## Artefatos e replay

| Arquivo | Conteúdo |
|---|---|
| `run.json` | Schema/versão, profile/arquitetura, configuração, comandos, ticks e resultados esperados |
| `trajectory.csv` | Snapshot inicial e um por tick; campos do projétil vazios quando inexistente |
| `events.jsonl` | Um evento por linha, na ordem emitida |
| `summary.json` | Resultado final, custo da execução/exportação e estatísticas ópticas |
| `opening.png`, `stable.png`, `collapsing.png` | Previews se o estado foi alcançado |
| `final.png` | HUD final |
| `frames/` | Sequência opcional, numerada por tick |

Cada run recusa sobrescrever seus arquivos principais. Uma execução interrompida pode deixar artefatos incompletos; usar outra pasta para uma nova tentativa. PNGs isolados de `render` usam o caminho solicitado e podem ser atualizados.

Replay usa a configuração resolvida e o schedule do manifesto, sem depender do TOML atual. Compara snapshot final e todos os eventos com tolerância absoluta `1e-7` mais relativa `1e-12` em números. Requer schema e versão do motor compatíveis. É conferência de reprodução, não assinatura criptográfica nem garantia bit a bit entre arquiteturas.

## Calibração de parâmetros

Os comandos `calibration-demo` e `calibrate` executam sem janela/GPU. Ajustam velocidade e/ou arrasto e, quando observado, volume médio da dose. Mantêm disparos inteiros fora do ajuste para validação; geram candidata TOML, relatório JSON e resíduos CSV em uma pasta nova. A candidata não substitui `config/default.toml`.

Consulte [manual de calibração](calibracao.md) para contrato JSON, opções, método, critérios e códigos de saída, e [resultado da calibração](resultado-calibracao.md) para a evidência sintética. A medição e a homologação no aparelho ficam para o final.

## Ambiente e distância no motor 0.2.0

O comando `conditions --at <segundos>` informa atmosfera, primeiro sólido na mira, decisão do envelope e impacto previsto. `[environment]` define temperatura, pressão, umidade, clima, visibilidade e rajadas; `[firing]` define os limites operacionais, e `world.obstacles` acrescenta caixas sólidas. Ver [contrato completo e exemplos](ambiente-e-disparo.md) e [resultados](resultado-ambiente.md).

`Ballistics::advance_at`, `acceleration_at`, `crossing_at` e `predict_wall_impact_at` recebem tempo simulado absoluto. Os métodos anteriores sem `_at` usam origem temporal zero; em loops com rajadas, use as variantes temporais. O núcleo calibra cada disparo com seu `launch_time_s` conhecido quando há rajadas.

O CSV de trajetória passa a ter 20 campos, com oito colunas de ambiente/distância após as 12 anteriores. Snapshot/manifesto incluem ambiente, primeiro sólido e última avaliação de disparo. A versão 0.2.0 recusa replays de 0.1.0; os relatórios anteriores são históricos. Configurações antigas sem novas seções usam densidade fixa, rajadas nulas, parede sólida, nenhum obstáculo e envelope desligado. O perfil principal ativa explicitamente o envelope.

## Líquido visual no motor 0.3.0

O comando `fluid-demo` exporta uma bancada independente com sequência de superfície, visão por partículas, CSV e relatório. O desktop aceita `--fluid-view` e `--time-scale`; F alterna modos e − alterna câmera lenta. `[render.liquid]` controla solver, material e câmera. Manual completo: [renderização de fluidos](renderizacao-fluidos.md); evidências: [resultado](resultado-fluidos.md).

A integração de `Renderer` exige `observe(snapshot, events)` em cada tick. `render` não avança partículas. Reset chama `reset_effects`; pausa congela o tempo visual. Replays continuam conferindo o núcleo; não comparam automaticamente os pixels do líquido. A versão 0.3.0 recusa manifestos 0.2.0 pela verificação de versão.

## Renderização GPU no motor 0.4.0

O desktop agora usa instâncias de partículas e uniformes para reconstruir superfície/material e compor portal/carga/HDR em WGSL. `Renderer::gpu_overlay` gera somente texto transparente, e `Renderer::view` informa o modo selecionado. `Renderer::render` mantém a referência CPU para a CLI. `Gpu::enable_effects` confere formatos, cria os recursos persistentes e recebe o cache óptico; `update_effects` envia o snapshot e as partículas sem avançar a física. `present` executa os passes e apresenta; `offscreen` faz readback somente quando solicitado.

`--gpu-render --at <s>` exporta um quadro real da GPU; `--gpu-demo` exporta amostras da carga, disparo e abertura em uma pasta nova. O JSON registra os tempos variáveis. S salva o resultado GPU, com conversão BGRA→RGBA quando necessária. `--cpu-renderer` preserva a referência CPU na janela para drivers sem os formatos dos efeitos. O antigo `--gpu-probe` permanece um teste isolado do apresentador de framebuffer. Comandos, orçamento e capacidades estão no [manual GPU](renderizacao-gpu.md); evidências no [resultado](resultado-gpu.md).

A configuração física mantém o schema 1. Como nas versões anteriores, a conferência de versão do replay recusa manifestos de versões anteriores, incluindo 0.3.0; reexecute cenários na versão atual para produzir novos manifestos.

## Fenda no motor 0.5.0

`[render.rift]` configura o campo externo e o formato da ruptura. `RiftSettings::validate` confere os valores; `portal_render::rift` fornece a referência `f64`. O desktop envia dois `vec4` adicionais e `rift.wgsl` desvia apenas consultas de fundo, reutilizando a interseção anterior fora do campo. Não há novos passes/texturas. O núcleo mantém o mesmo schema físico e a mesma balística. A conferência de versão de replay recusa manifestos 0.4.0, como já fazia para versões anteriores.

Use `config/visual/rift.toml` para inspeção. Equações, unidades, controles e diferença entre a composição visual e Einstein estão no [manual da fenda](fenda-espaco-tempo.md); veja os [resultados](resultado-fenda.md). Os dois testes gráficos serializam seus contextos para evitar a falha nativa observada com compilação concorrente no Mesa llvmpipe.

## Navegação e energia no motor 0.6.0

`network.enabled=true` ativa um catálogo que corresponde a `portal.destinations`. `geodesy` converte WGS84 e `network::plan` fornece o orçamento fictício e a pose da saída. A CLI `plan --destination N` combina esse plano com a avaliação inicial de ambiente/alvo. A simulação revalida antes da dose, usa a carga calculada, debita o campo uma vez e registra perdas/liberação no ledger. `PortalPair` identifica as duas bocas com abertura comum; as transformações rígidas são bidirecionais.

O GPU apresenta uma sala procedural pela entrada, com perspectiva/orientação transformadas; não há mapa geográfico ou travessia automática. O ganho do campo gráfico depende da energia específica configurada. Os dados novos estão no Snapshot e nos eventos; o CSV básico mantém 20 colunas. Replays de 0.5.0 são recusados pela conferência de versão. Veja [manual](navegacao-e-portais.md), [resultado](resultado-rede.md) e o perfil `config/network/demo.toml`.

## Corpo e câmera no motor 0.7.0

`player::Player` é um controlador cinemático independente, atualizado por passo fixo no desktop. Sua cápsula colide com chão, AABBs e paredes de âncora; a travessia verifica volume e saída antes de mapear posição, velocidade e olhar. `Gpu::set_camera` fornece a pose dos olhos. O shader consulta o mesmo cenário pelos dois lados, substituindo a sala procedural citada no registro 0.6.0 acima.

`config/network/traversal.toml` habilita o avatar e um par com folga para o corpo de teste. `--walk-demo` grava uma ida e volta, quadros e entradas por tick sem abrir janela. O movimento não altera o manifesto de replay do dispositivo nem seus recursos; a trilha separada ainda não tem comando de importação no CLI. Consulte [manual e limites](movimentacao-e-travessia.md) e [resultado](resultado-travessia.md). Replays 0.6.0 são recusados pela conferência de versão, como nas atualizações anteriores.

## Rotina de verificação

```bash
bash scripts/check.sh
bash scripts/check.sh --offline
bash scripts/cargo.sh doc --no-deps --workspace
```

Os testes de referência ficam em `crates/portal-core/tests`, testes de PNG/HUD em `portal-render/tests` e workflow real da CLI em `portal-cli/tests`. Acrescentar casos com referência independente ao alterar modelos. Atualizar MathML, exemplos e [mapeamento de cálculos](calculos-implementados.md) junto da equação em Rust.

A antiga configuração foi preservada em [legado](legado/config-python.toml); o esqueleto vazio, entrada de impressão, testes vazios e dependências Python foram retirados após a execução da CLI Rust.

## Entrada por toque em 0.7.1

`--touch-controls` ativa o personagem com painel clicável, sem captura do mouse. `touch::buttons` compartilha o layout com o teste de clique; `touch::source_point` remove a escala e as margens do apresentador. O desktop mantém direção, postura e corrida entre toques e limpa o movimento ao parar, pausar ou perder foco. Eventos sem código físico usam a tecla lógica como alternativa. O perfil `config/network/mobile.toml` oferece formato vertical; [manual e verificações](controles-mobile.md).

## Mouse de desktop em 0.7.2

`--mouse-controls` ativa uma alternativa interativa ao painel mobile. O módulo `mouse_navigation` converte botões e rolagem em entrada de locomoção e calcula o olhar por diferenças de posição absoluta normalizada. O desktop limpa estados ao perder a imagem, pausar e reiniciar. Não modifica o grafo GPU ou os modelos físicos. Veja [gestos, limites e testes](controles-mouse.md).
