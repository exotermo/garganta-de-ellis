# Ambiente, condições adversas e distância para disparo

Disponível no motor Rust **0.2.0**, sem janela ou sensores obrigatórios. Temperatura, pressão e umidade podem determinar a densidade do ar; vento médio e rajadas afetam a balística. Uma consulta à cena encontra o primeiro sólido na mira, e o envelope configurável decide se a tentativa de disparo pode começar e se o lançamento pode ocorrer após a carga.

Todas as entradas desta entrega são de **simulação**. A medição no aparelho continua para a etapa final. Os perfis são exemplos sintéticos; seus limites não são características medidas do fluido ou do equipamento.

## Executar

```bash
# Conferir o cenário principal, incluindo primeiro sólido e decisão de disparo
bash scripts/run.sh conditions

# Examinar um cenário de chuva/vento no instante simulado de 0,3 s
bash scripts/run.sh conditions --config config/adverse/rain-wind.toml --at 0.3

# Simular a tentativa: usar uma pasta nova para cada execução
bash scripts/run.sh simulate --config config/adverse/rain-wind.toml --seconds 4 --no-optics --output output/runs/meu-clima
bash scripts/run.sh replay output/runs/meu-clima/run.json

# Examinar o bloqueio por obstrução antes da parede
bash scripts/run.sh conditions --config config/adverse/blocked.toml

# Abrir o mesmo cenário na janela
bash scripts/run.sh desktop --config config/adverse/rain-wind.toml

# Predição balística com fase de lançamento explícita
bash scripts/run.sh predict --config config/adverse/rain-wind.toml --launch-time-s 2
```

`conditions --at` consulta o possível lançamento naquele instante e não avança a carga. O comando retorna código 0 para um diagnóstico válido, inclusive quando `permitted=false`; erro de configuração/tempo retorna 1. `simulate` registra a rejeição em eventos/snapshot e pode terminar com sucesso mesmo sem disparar. `predict` avalia a trajetória e a sensibilidade assumida, sem aplicar os limites operacionais de `[firing]`; consulte `conditions` para a decisão completa.

A CLI offline direta também funciona:

```bash
bash scripts/cargo.sh run --locked --offline --release -p portal-cli -- conditions --config config/adverse/fog.toml
```

## Atmosfera e clima

| Campo em `[environment]` | Unidade/domínio | Efeito |
|---|---|---|
| `air_density_model` | `fixed` ou `moist_ideal_gas` | Escolhe densidade nominal ou calculada |
| `temperature_c` | −40 a 60 °C | Densidade no modo calculado e envelope operacional |
| `pressure_pa` | 20000 a 110000 Pa | Pressão local na densidade calculada; não pressão reduzida ao nível do mar |
| `relative_humidity` | Fração 0 a 1 | Pressão parcial de vapor e densidade; referência sobre água líquida, também abaixo de zero |
| `setting` | `indoor`, `outdoor` | Identifica a condição; não elimina vento automaticamente |
| `weather` | `clear`, `rain`, `fog`, `snow` | Identifica o clima; neve também participa do envelope |
| `precipitation_mm_h` | 0 a 1000 mm/h | Taxa equivalente em água líquida; avaliada pelo envelope |
| `visibility_m` | 0 a 1000000 m | Limite explícito de visibilidade para alvo e impacto previsto |
| `gust_amplitude_m_s` | Vetor no referencial local | Amplitude da rajada; zero desativa variação temporal |
| `gust_period_s` | 0,05 a 3600 s | Período da onda prescrita |
| `gust_phase_rad` | Radianos, entre −1000 e 1000 | Fase conhecida da rajada |

O modo calculado soma densidades de ar seco e vapor como gases ideais. Usa `R_d=287,05`, `R_v=461,5 J/(kg·K)` e a aproximação de Magnus para a saturação. Fontes: [NPL para saturação/RH](https://www.npl.co.uk/resources/q-a/dew-point-and-relative-humidity), [NASA POWER para constantes e mistura ideal](https://power.larc.nasa.gov/docs/methodology/meteorology/relative-humidity/) e [NASA Glenn para equação de estado](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/equation-of-state/). Equações, hipóteses e exemplos estão na [pasta MathML 27](matematica/27-atmosfera-umida/README.md).

O perfil principal preserva `air_density_model="fixed"` e `earth.air_density_kg_m3=1.225`, para manter a referência anterior. **Para temperatura/pressão/umidade alterarem o arrasto, selecione `moist_ideal_gas`**, como nos perfis de clima fornecidos. Mesmo no modo fixo, o envelope verifica temperatura e demais condições.

Nesta versão, chuva não adiciona uma força arbitrária ao projétil, e neblina não altera automaticamente a densidade por massa de gotas suspensas. Declare precipitação/visibilidade junto do rótulo meteorológico; o rótulo não inventa seus valores. A temperatura é a do ar ambiente: não há aquecimento/resfriamento do fluido, congelamento, evaporação, deformação ou alteração de reologia inferidos sem dados. As condições termodinâmicas são uniformes e constantes durante cada execução.

## Vento e tempo

`earth.wind_m_s` continua sendo o vetor médio em m/s. O campo local é:

```text
w(t) = wind_m_s + gust_amplitude_m_s × sin(2πt/gust_period_s + gust_phase_rad)
```

`+X` é lateral, `+Y` para cima e `+Z` para frente. O vetor aponta para onde o ar se move; uma direção meteorológica “vento de norte” precisa ser convertida ao referencial antes de entrar no motor. A rajada é uniforme no espaço, determinística, sem turbulência/obstáculos aerodinâmicos ou previsão meteorológica real. Sua fase é conhecida porque foi definida pelo cenário.

Cada estágio do RK4 recebe seu próprio tempo absoluto. O impacto refinado também integra com esse mesmo relógio. A regra de resolução exige pelo menos 32 passos por período quando a amplitude não é zero, além da guarda existente de arrasto. Não há aumento silencioso do passo para acelerar o cenário. Veja [MathML 28](matematica/28-vento-rajadas/README.md).

## Distância e sólidos

A cena possui o chão, a parede-alvo finita e até 32 caixas alinhadas aos eixos em `world.obstacles`. `world.wall_solid=false` retira a parede das consultas de sólido/colisão. Uma caixa é declarada explicitamente sólida; não há inferência de material. Exemplo:

```toml
[world]
wall_solid = true
wall_center_m = { x = 0.0, y = 1.5, z = 4.0 }

[[world.obstacles]]
id = "barreira"
min_m = { x = -0.4, y = 0.0, z = 2.0 }
max_m = { x = 0.4, y = 2.5, z = 2.2 }
```

Cada caixa exige ID único e dimensões positivas de ao menos 1 mm, com tolerância numérica de 1 nm. Os limites compartilham o referencial do cenário. A distância informada é a primeira interseção não negativa de um raio do bico ao longo da mira normalizada: **não é comprimento da trajetória curva**. A parede precisa conter o ponto de interseção. Chão ou caixa antes da parede bloqueiam o alvo selecionado.

Sem interseção, `first_solid=null` e o HUD mostra `-- M`/`NO TARGET`. Origem dentro de uma caixa produz distância zero, que não significa ausência de dado e não habilita a parede por trás dela. O relatório identifica `distance_source="known_virtual_geometry"`. Um futuro sensor precisará de timestamp, validade e pose; não será tratado automaticamente como uma normal/área de parede conhecida.

Além do raio, o motor avalia a trajetória curva: uma caixa pode estar fora da mira e ainda interceptar a dose desviada por gravidade/vento. Os contatos são refinados por face durante o passo, e o primeiro contato conhecido vence. A consulta reta usa interseção de intervalos de planos paralelos, conforme o [PBRT](https://www.pbr-book.org/4ed/Shapes/Basic_Shape_Interface); a integração curva é própria. Veja [MathML 29](matematica/29-distancia-solidos/README.md).

Somente a parede selecionada pode receber a abertura nesta versão. Caixas são obstáculos; não há seleção automática de uma face de caixa como novo destino, malhas livres, colisão de corpo com raio finito ou objetos móveis. A regra anterior de encerrar a tentativa quando cruza o plano fora da parede continua como `outside_wall`, sem declarar contato sólido nessa região. Tangências/múltiplos cruzamentos dentro do mesmo passo podem exigir refinamento do passo.

## Decisão de disparo

O [perfil principal](../config/default.toml) ativa `[firing].enabled=true`. Configurações antigas sem essa seção preservam `false`, para manter seu comportamento de tentativa direta. O envelope controla a aceitação do comando e o lançamento; as forças e colisões permanecem ativas mesmo quando ele é desligado.

| Campo em `[firing]` | Padrão provisório |
|---|---|
| `min_distance_m`, `max_distance_m` | 0,25 e 30 m |
| `min_temperature_c`, `max_temperature_c` | −10 e 45 °C |
| `max_wind_m_s` | 15 m/s, aplicado a `||média||+||amplitude||` |
| `max_precipitation_mm_h` | 10 mm/h |
| `allow_snow` | `false` |

Esses valores são escolhas editáveis do projeto; não são alcance físico comprovado, limites medidos ou certificação de operação do aparelho. A visibilidade vem de `[environment]` e também limita a distância. Todas as condições precisam passar: temperatura, vento, precipitação/neve, primeiro sólido igual à parede, distância, visibilidade, predição alcançando a parede e espaço para a abertura.

No acionamento, uma rejeição mantém `IDLE` e os recursos. Depois da carga, a conferência se repete com a nova fase da rajada, antes do débito da dose e do custo de disparo. Se falhar nesse ponto, o motor retorna a `IDLE` e preserva a energia já carregada; não a desfaz. O teste usa uma parede estreita que comporta o impacto inicialmente e deixa de comportá-lo na fase após 2 s de carga.

O relatório fornece `policy_enabled`, `conditions_met`, `permitted`, `reasons`, `predicted_impact` e `prediction_error`. Se a política está desligada, `permitted=true` mesmo com condições não satisfeitas; `reasons` preserva o diagnóstico. Com falha ambiental/distância, a predição cara é dispensada. Se a balística falha, retorna `predicted_miss` com descrição em `prediction_error`. O evento de rejeição registra o primeiro motivo; o snapshot guarda a avaliação completa mais recente. Sintaxe matemática: [MathML 30](matematica/30-condicoes-disparo/README.md).

A predição tem teto de 200000 passos, e a cena limita obstáculos para conter o trabalho. A avaliação ocorre por tentativa/conferência de lançamento; não é recalculada integralmente a cada tick de HUD.

## Perfis fornecidos

Os arquivos em [config/adverse](../config/adverse/rain-wind.toml) são configurações **independentes**. Campos ausentes usam os padrões Rust; eles não são sobrepostos automaticamente a `config/default.toml` ou a uma candidata calibrada. Para experimentar uma calibração específica, copie suas seções físicas para uma nova configuração e declare as condições nela; não misture dados de condições diferentes sem verificar a transferência dos parâmetros.

| Perfil | Condição sintética e resultado esperado |
|---|---|
| [rain-wind](../config/adverse/rain-wind.toml) | Chuva de 3 mm/h, vento médio e rajada lateral; tentativa permitida |
| [indoor](../config/adverse/indoor.toml) | Ambiente interno com ar parado explicitamente configurado; permitido |
| [heat](../config/adverse/heat.toml) | 50 °C; temperatura fora do envelope |
| [snow](../config/adverse/snow.toml) | −15 °C e neve; bloqueio por temperatura e precipitação |
| [fog](../config/adverse/fog.toml) | Visibilidade de 2 m, alvo a 4 m; bloqueio |
| [strong-wind](../config/adverse/strong-wind.toml) | Média/amplitude com limite conservador de 20 m/s; bloqueio |
| [blocked](../config/adverse/blocked.toml) | Barreira a 2 m antes do alvo a 4 m; bloqueio |
| [far-target](../config/adverse/far-target.toml) | Alvo a 50 m; fora da faixa |
| [no-solid](../config/adverse/no-solid.toml) | Parede declarada não sólida e nenhum contato na mira; sem alvo |

## HUD, exportação, calibração e compatibilidade

O HUD exibe distância ao primeiro sólido virtual, temperatura, umidade, módulo do vento em m/s e bloqueio após uma tentativa rejeitada. A curva lateral é uma prévia no instante da avaliação mais recente, inicialmente em `t=0`; não é o histórico medido de uma dose. Com o envelope desligado, a prévia permanece no tempo zero. A óptica de Ellis e a escala energética continuam independentes dessas condições.

`trajectory.csv` mantém os 12 campos originais e acrescenta oito: `temperature_c`, `pressure_pa`, `relative_humidity`, `air_density_kg_m3`, `wind_x_m_s`, `wind_y_m_s`, `wind_z_m_s`, `first_solid_distance_m`. Ausência de distância fica em branco. Snapshot/manifesto registram ambiente, primeiro sólido e última avaliação; o manifesto inclui configuração completa para replay. Um impacto em caixa, quando a tentativa direta é permitida, emite `obstacle_impact` e encerra o voo.

Em calibração com rajadas, cada disparo exige `launch_time_s` absoluto no relógio do cenário, além dos tempos de posição relativos à saída. Sem rajadas, o campo é opcional e a ausência assume zero. O gerador sintético passou a registrar esse campo. Não inferimos a fase da rajada, o vento, a temperatura ou a densidade simultaneamente com velocidade/arrasto. Essas condições permanecem entradas conhecidas; ver [calibração](calibracao.md).

A versão foi elevada para 0.2.0 porque snapshots, CSV e comportamento de contato foram ampliados. Replays de 0.1.0 são recusados pela verificação de versão; seus relatórios continuam como evidência histórica. TOMLs antigos continuam aceitos com os padrões de compatibilidade descritos acima.

## Evidências

[Resultado desta entrega](resultado-ambiente.md), [fontes primárias](pesquisa/fontes.md), [código de ambiente](../crates/portal-core/src/environment.rs), [geometria](../crates/portal-core/src/scene.rs), [envelope](../crates/portal-core/src/firing.rs) e [testes](../crates/portal-core/tests/adverse.rs). A homologação física segue adiada.
