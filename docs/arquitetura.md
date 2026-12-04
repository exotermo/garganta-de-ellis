# Arquitetura do motor Rust

## Estado da implementação

A arquitetura está materializada em `crates/`. O [manual](motor-rust.md) descreve as APIs efetivas e os relatórios registram testes. A versão 0.4.0 usa física, PBF, cache óptico e texto na CPU; o desktop calcula superfície, material, cena e efeitos do portal em passes GPU. A CLI preserva a superfície CPU de referência. Consulte o [grafo de renderização](renderizacao-gpu.md). Desde 0.5.0, um [campo compacto de distorção](fenda-espaco-tempo.md) atua nas consultas de fundo, separado da física e da profundidade das partículas. A câmera móvel e a cápsula humana estão implementadas desde 0.7.0; entrada de toque e mouse chegaram em 0.7.1/0.7.2. Worker óptico, LUT radial e adaptadores físicos permanecem futuros. Consulte o [estado atual](CONTEXTO.md).

## Modelo escolhido

Um monólito modular, com núcleo numérico independente e portas/adaptadores nas fronteiras. É uma decisão de projeto para a escala atual; não uma alegação de que toda arquitetura limpa exige estes pacotes. O princípio de isolar a aplicação de tecnologias externas vem de [Cockburn](https://alistair.cockburn.us/hexagonal-architecture/).

Comparação das alternativas:

| Alternativa | Uso neste projeto |
|---|---|
| Um único executável com tudo misturado | Útil para experimento descartável; dificultaria testar física sem janela |
| Núcleo modular com adaptadores | Escolhido: CLI, janela, testes e prop compartilham regras |
| Engine geral com ECS | Reavaliar se surgir um cenário com muitas entidades; desnecessário ao primeiro disparo |
| Serviços separados/rede obrigatória | Sem necessidade atual; adicionariam operação e latência ao dispositivo |
| Vulkan direto como fundação | Adiado: aumenta responsabilidades antes de haver medição |

## Pacotes propostos

```text
Cargo.toml                    # workspace implementado
crates/
  portal-core/src/
    domain/                   # recursos, estados, eventos, unidades
    physics/                  # gravidade, balística, reologia, óptica
    calibration/              # dados tipados, ajuste offline, métricas e exemplo sintético
    environment.rs            # atmosfera local, vento prescrito e snapshot ambiental
    scene.rs                  # raio de distância e primeiro contato com sólidos
    firing.rs                 # avaliação do envelope de disparo
    simulation/               # ticks, comandos, aplicação das regras
  portal-cli/src/             # configuração, cenários, CSV, replay
  portal-render/src/          # framebuffer, HUD, líquido e material CPU
  portal-desktop/src/         # winit, entrada e montagem dos adaptadores
config/default.toml           # esquema Rust 1
assets/                       # fontes, texturas de teste, céus
scenarios/                    # cenários determinísticos pequenos
```

Os quatro pacotes estão implementados. Workspace Cargo organiza pacotes relacionados; essa ferramenta não impõe a arquitetura. [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)

```mermaid
flowchart TD
    Desktop[portal-desktop: janela e entrada] --> Render[portal-render: imagens e HUD]
    Desktop --> Core[portal-core: domínio, física, simulação]
    Render --> Core
    CLI[portal-cli: cenários, CSV e replay] --> Core
    Hardware[Adaptadores de sensores e display] --> Core
```

As setas representam dependências de código. Em execução, snapshots podem seguir do core para adaptadores sem inverter as dependências: os tipos de dados e contratos pertencem ao núcleo. O renderer não altera entidades do domínio.

A [calibração offline](calibracao.md) pertence ao núcleo: `calibrate(&Config, &Dataset, &Options)` retorna um relatório e uma configuração candidata, sem I/O e sem mutação da configuração recebida. O adaptador CLI interpreta JSON, grava TOML/JSON/CSV e define o código de saída. A previsão usa a balística compartilhada; a otimização só lê disparos `fit`. O grupo `validation` é usado na avaliação posterior e nos critérios de aprovação, sem ajustar parâmetros.

O ambiente fornece densidade e vento temporal para essa mesma balística. A cena compartilha consultas de contato entre simulação e predição. `firing::assess(&Config, time_s)` é uma consulta pura; `Simulation` aplica sua decisão antes de carregar e antes de consumir a dose. O snapshot registra a avaliação mais recente sem refazer toda a previsão a cada leitura; a CLI `conditions` oferece a consulta explícita. Nenhum desses módulos acessa sensores, rede ou GPU.

O [fluido visual 0.3.0](renderizacao-fluidos.md) fica em `portal-render/liquid.rs`; recebe todo tick/evento por `Renderer::observe`. `liquid_surface.rs` preserva profundidade, espessura e material CPU de referência. `ShotFired` origina a emissão sem escrever na simulação do núcleo. No desktop 0.4.0, instâncias e uniformes alimentam `effects.rs` e seus shaders, com cache óptico enviado uma vez e texto transparente por `Renderer::gpu_overlay`. Portanto, contabilidade e predição calibrável não dependem da frequência de desenho. Readback fica restrito a capturas e diagnósticos.

## Contratos iniciais

| Contrato proposto | Conteúdo e responsabilidade |
|---|---|
| `Simulation::step(command_batch)` | Avança exatamente um tick configurado; não lê relógio/teclado/GPU |
| `SimulationSnapshot` | Estado consistente, recursos, trajetória e indicadores; dados próprios sem referências à GPU |
| `DomainEvent` | Tick, sequência, tipo e valores relevantes; drenagem controlada da fila |
| `Scenario` | Parede, gravidade, vento, pose do emissor e parâmetros iniciais |
| `SensorSample` | Valor SI, timestamp monotônico, referencial, incerteza e validade |
| `DisplaySink` | Recebe quadro ou comandos conforme capacidade explícita do adaptador |
| `FrameExporter` | Recebe imagem/metadados por solicitação; não é obrigação de cada frame |

`Simulation`, snapshots e eventos estão implementados; os contratos de sensores/display físico continuam propostos. Usar structs/enums simples antes de traits genéricas. Criar uma trait quando houver troca real de implementação. Evitar hierarquias de classes traduzidas literalmente para Rust.

## Referenciais, unidades e precisão

- Mundo local cartesiano: `+X` direita, `+Y` cima, `+Z` à frente; gravidade uniforme em `−Y`. Definir o sinal do yaw/pitch na implementação.
- Câmera usa uma base explícita de direita/cima/frente no mundo; a conversão para clip space pertence ao renderer.
- Física em metros, segundos, quilogramas, pascals, joules e watts. Converter mL somente na fronteira de configuração/UI.
- Usar `f64` na referência física; verificar valores finitos. Não presumir suporte/velocidade de `f64` em shaders.
- Conversão para `f32` gráfico é explícita e comparada à referência. Origem local evita coordenadas excessivamente grandes.
- Tipos como `EnergyJ` e `VolumeM3` devem impedir misturas acidentais. Se uma biblioteca de unidades tornar o início complexo, usar newtypes documentados.
- Plano armazena ponto e normal unitária; pose de sensor/bico exige transformação extrínseca calibrada.

## Estado e regras de transição

| Estado | Entrada/saída prevista |
|---|---|
| `IDLE` | Seleciona destino e aceita gatilho com parâmetros válidos |
| `CHARGING` | Integra carga até limiar; aceita cancelamento; não inventa energia por duração fixa |
| `FIRING` | Debita dose/custo uma única vez e cria o projétil |
| `IN_FLIGHT` | Integra movimento; impacto válido abre; expiração/ausência de alvo encerra sem portal |
| `OPENING` | Animação fictícia e custo de abertura explicitamente configurados |
| `STABLE` | Dreno e limite máximo de 60 s; energia insuficiente antecipa colapso |
| `COLLAPSING` | Animação fictícia, depois retorno a `IDLE` |

As transições de recusa/falha devem ter motivos estruturados. `FAULT` pode ser adicionado como estado quando houver recuperação definida; não usar um estado genérico para ocultar erros de configuração. Definir prioridade para timeout e falta de energia no mesmo tick. Proposta: calcular o primeiro instante do evento, desempatar por ordem documentada e emitir cada encerramento uma vez.

## Laço de execução

1. Adaptador mede tempo monotônico e converte entradas em comandos ordenados.
2. Acumulador determina quantos ticks completos estão pendentes.
3. Core avança ticks fixos e produz snapshots/eventos.
4. Renderer interpola somente estado visual contínuo; recursos e estados discretos vêm do último snapshot concluído.
5. Janela apresenta; exportador/hardware recebem saídas segundo suas próprias frequências.

Acumulador e interpolação se apoiam no padrão descrito por [Glenn Fiedler](https://gafferongames.com/post/fix_your_timestep/). O limite de ticks por iteração é uma decisão nossa: preservar backlog e reportar atraso. Em teste offline, processar todos os ticks. Se houver sobrecarga, degradar o desenho; não alterar silenciosamente `dt`.

O modo de demonstração usa tempo simulado. O prop trata perda de conexão por relógio monotônico independente, evitando que uma simulação pausada retenha uma indicação física indefinidamente.

## Pipeline gráfico

Duas saídas: cena de inspeção e HUD 320×240. Não prometer que o display físico mostrará a mesma cena desktop nem que a GPU escreve diretamente em um TFT SPI.

Perfil básico proposto: textura do portal + geometria simples + fragment shaders + HUD. Ler capabilities antes de pedir features. Mapas CPU podem ser enviados como textura; compute e recursos experimentais ficam opcionais. [Limites wgpu](https://docs.rs/wgpu/30.0.0/wgpu/struct.Limits.html)

Optar por `winit` para janela/eventos e `wgpu` para GPU após experimento. São responsabilidades separadas; `winit` não fornece o motor físico ou renderer. [winit oficial](https://github.com/rust-windowing/winit)

Não fazer readback GPU→CPU de todo frame por padrão. Para display físico, comparar composição CPU do HUD, envio de comandos e readback assíncrono. O melhor caminho depende do barramento e deve ser medido.

## Eventos, concorrência e memória

Começar em uma thread. Funções numéricas puras e snapshots permitem mover tarefas depois. Quando necessário, usar worker óptico com fila limitada, cancelamento de pedidos antigos e chave de configuração; a imagem atrasada não pode sobrescrever uma solicitação nova.

A máquina de estados não deve depender da velocidade do worker. Logs, eventos e quadros não podem crescer sem limite. Assets compartilhados são imutáveis; framebuffer e buffers são reutilizados. ECS, plugins dinâmicos, rede e scheduler complexo ficam fora do primeiro marco.

## Configuração e reprodução

- Arquivo versionado com parâmetros e categoria de evidência.
- Valores realistas medidos separados dos parâmetros fictícios.
- Replay grava versão do esquema, build, configuração completa, sequência de comandos e seed.
- Passo fixo ajuda a repetir uma execução, mas ponto flutuante e backends diferentes podem divergir. Comparar por tolerâncias e por sequência de eventos, não por promessa universal de igualdade bit a bit.
- Testes de referência executam sem GPU. Assets com hash/licença registrados para comparar imagens.

## Aprendizado de Rust associado às entregas

P1: Cargo, módulos, `Result`, enums e structs. P2: ownership/borrowing e tipos de unidades. P3: vetores, funções puras e testes. P4/P5: ciclo de eventos, buffers e WGSL. P7: concorrência somente se necessária.

Ownership é verificado pelo compilador, mas isso não prova correção matemática nem elimina erros em FFI/código `unsafe`. [Livro Rust](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
