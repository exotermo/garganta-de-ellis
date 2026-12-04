# Navegação, fluido energizado e par de portais — 0.7.0

A simulação agora planeja uma conexão antes de disparar. Um destino possui posição, orientação e uma âncora virtual confirmada. O planejamento calcula uma reserva de carga; o disparo deposita energia no modelo de fluido; o impacto abre um par entrada/saída com abertura sincronizada. A saída pode ser vista pela entrada em uma cena procedural GPU.

Essa é a primeira implementação do mecanismo proposto. O orçamento é uma **política fictícia configurável**, não uma previsão da energia para criar um wormhole real. A metáfora do tecido dobrado motiva a conexão entre dois lugares, mas não constitui uma equação de formação física.

```bash
# Consultar sem disparar ou consumir recursos
bash scripts/run.sh plan --config config/network/demo.toml --destination 0
bash scripts/run.sh plan --config config/network/demo.toml --destination 1
bash scripts/run.sh plan --config config/network/demo.toml --destination 2

# Carregar, disparar e observar o ambiente conectado
bash scripts/run.sh desktop --config config/network/demo.toml --backend vulkan
```

Espaço dispara; Tab seleciona ALPHA/BETA/GAMMA quando o aparelho está livre; C cancela/fecha as duas bocas; P pausa; S captura. No perfil, ALPHA usa posição local, BETA usa coordenadas geodésicas sintéticas e GAMMA está sem confirmação para demonstrar o bloqueio. O HUD mostra carga planejada, separação e conexão. Não existe serviço de mapas ou receptor GPS conectado nesta versão.

## Destino e orientação

`network.enabled` é false por padrão e preserva o modo anterior. Quando true, `network.destinations` deve corresponder por índice e nome a `portal.destinations`. O [exemplo completo](../config/network/demo.toml) mostra o contrato.

| Campo do destino | Significado |
|---|---|
| `name` | Nome igual ao destino selecionável |
| `position_m` | Posição em coordenadas locais, se não houver geodetic |
| `geodetic` | Latitude/longitude em graus e altitude **elipsoidal** em metros |
| `normal`, `up` | Orientação da saída no referencial local da origem; não podem ser paralelos |
| `anchor_confirmed` | Hipótese explícita de âncora virtual conhecida, false por padrão |
| `clearance_width_m`, `clearance_height_m` | Espaço virtual disponível, 2×3 m por padrão |

Usar `geodetic` exige `position_m={x=0,y=0,z=0}` para evitar duas posições concorrentes. `network.origin` fixa a referência. A conversão WGS84 usa ECEF e projeta a diferença nos eixos locais: X=leste, Y=cima, Z=norte. É uma reordenação E/U/N da base ENU, mantida fixa na origem. O orçamento mede a separação do emissor à saída; a distância entre as bocas pode diferir pelo deslocamento do disparo até a parede. A separação é a distância da **corda tridimensional**, não uma rota pela superfície terrestre. Em grandes distâncias, o eixo Y desse referencial deixa de representar a vertical local do destino.

Constantes do elipsoide vêm da [NGA](https://earth-info.nga.mil/index.php?action=wgs84&dir=wgs84). Conversões e base local seguem a [ESA/Navipedia](https://gssc.esa.int/navipedia/index.php/Ellipsoidal_and_Cartesian_Coordinates_Conversion) e suas [transformações ECEF/ENU](https://gssc.esa.int/navipedia/index.php/Transformations_between_ECEF_and_ENU_coordinates). Não há correção de geóide, época tectônica, precisão GPS medida ou orientação derivada de bússola.

Coordenadas não confirmam espaço livre ou uma superfície remota. `anchor_confirmed` e as dimensões são dados assumidos do cenário. Sua validação física e comunicação remota continuam pendentes.

## Duas bocas conectadas

A entrada recebe a posição real do impacto e a orientação da parede. A saída recebe a pose do destino. `Snapshot.portal_pair` existe em Opening/Stable/Collapsing, com um único identificador e a mesma abertura para ambas as bocas. A seleção de destino permanece bloqueada durante o ciclo. Ao fechar, o par deixa de existir.

Para cada boca, montamos uma base ortonormal `B=[right,up,normal]`. A conexão usa uma rotação local de 180° sobre o eixo vertical:

```text
F = diag(−1, 1, −1)
R_AB = B_B F B_Aᵀ
p_B = center_B + R_AB (p_A − center_A)
v_B = R_AB v_A
```

A transformação inversa troca A/B. Ela preserva comprimento, velocidade e orientação espacial; não usa reflexão com determinante negativo. Quem entra contra a normal da entrada sai a favor da normal da saída. Essa é uma identificação geométrica escolhida para a simulação, não uma integração dinâmica de um túnel relativístico.

As primitivas `Mouth::map_point/map_direction` funcionam nos dois sentidos. Desde 0.7.0, há [câmera móvel, cápsula humana, colisões e travessia de ida e volta](movimentacao-e-travessia.md). O shader consulta o cenário compartilhado através das duas bocas em uma passagem, substituindo a sala procedural da versão anterior. Não há recursão entre portais, navegação temporal ou terreno real das coordenadas GPS. A óptica estática de Ellis continua disponível no modo anterior; a distorção externa permanece visual.

## Orçamento de energia

Para área ideal `A=π·width·height/4`, separação `d` e duração estável `T`, a política calcula:

```text
E_campo = field_base_j + field_j_per_m2 · A + distance_j_per_m · d
E_bruta = E_campo / delivery_efficiency
E_perdas = E_bruta − E_campo
P_manutenção = device.drain_power_w + maintenance_w_per_m2 · A
E_alvo = max(device.fire_threshold_j,
             device.firing_cost_j + E_bruta + device.opening_cost_j
             + P_manutenção · T + reserve_j)
t_carga_restante = max(E_alvo − E_armazenada,0) / P_líquida_do_reator
```

Todos os coeficientes são parâmetros de projeto. **Não existe uma lei física validada proporcional à distância ou à área que forneça o custo para abrir portais.** O cálculo é útil para desenvolver controle, contabilidade e interface do simulador. Não é autorização para dimensionar ou energizar um dispositivo físico.

No disparo, o reservatório energético perde `device.firing_cost_j + E_bruta` uma única vez; o fluido perde uma dose. Na abertura, paga `opening_cost_j`; em Stable, paga a manutenção por tempo. A carga reserva a duração estável completa; cancelamentos preservam a energia de manutenção ainda não usada. O comportamento legado permanece quando `network.enabled=false`.

## Canais opostos e energia no fluido

Os canais representam fases opostas de campos com energias **positivas**:

```text
E_A = f · E_campo
E_B = (1−f) · E_campo
E_A + E_B = E_campo
erro_de_equilíbrio = |2f−1|
```

`positive_phase_fraction` define f. O erro de fase é medido em relação à oposição nominal; `phase_error_rad=0` representa esse ponto configurado. A conexão é bloqueada acima de `max_phase_error_rad` ou `max_phase_imbalance`. Esses erros são entradas assumidas do cenário; não há sensores ou malha fechada de controle físico.

Interferência destrutiva não transforma essas duas energias em zero. O modelo mantém um ledger do campo: energia depositada, armazenada, perdas de conversão e liberação para calor. Ao cancelar o voo, errar o alvo ou terminar o fechamento, o campo armazenado é transferido ao acumulador de calor, sem crédito de energia ao reservatório. Esse calor é contabilidade: não atualiza temperatura ambiente nem implementa um solver térmico.

O fluido recebe energia específica `e=E_campo/m_dose`. Exigir `e≥minimum_specific_field_j_per_kg` é uma regra fictícia. A intensidade do potencial gráfico é multiplicada por:

```text
gain = clamp(E_campo_armazenada / (m_dose · reference_specific_field_j_per_kg), 0, 1)
```

Esse ganho liga a quantidade registrada no fluido à distorção visual; não calcula curvatura a partir do tensor energia-momento. Não altera massa efetiva, arrasto, gravidade ou calibração da dose. As fases também modulam as faixas gráficas da câmara.

## Padrões da política

| Parâmetro | Padrão | Unidade |
|---|---:|---|
| `field_base_j` | 1.000.000 | J |
| `field_j_per_m2` | 200.000 | J/m² |
| `distance_j_per_m` | 10 | J/m |
| `maintenance_w_per_m2` | 10.000 | W/m² |
| `delivery_efficiency` | 0,8 | fração |
| `reserve_j` | 100.000 | J |
| `positive_phase_fraction` | 0,5 | fração |
| `phase_error_rad` | 0 | rad |
| `max_phase_error_rad` | 0,2 | rad |
| `max_phase_imbalance` | 0,1 | fração |
| `minimum_specific_field_j_per_kg` | 1.000.000 | J/kg |
| `reference_specific_field_j_per_kg` | 100.000.000 | J/kg |

O plano é recusado antes de carregar/consumir dose quando faltam âncora, espaço de saída, energia específica, equilíbrio de fase ou capacidade energética. O envelope de ambiente/alvo continua sendo verificado antes da carga e novamente antes do lançamento. O comando `plan` apresenta ambas as avaliações iniciais; condições variáveis ainda podem impedir o lançamento depois da carga.

## Relação com a hipótese física

Uma grande energia positiva no fluido não implica, por si só, uma topologia de wormhole. Energia de campo com fase oposta também não equivale à densidade de energia negativa discutida em modelos de wormholes. A distinção e as limitações físicas são discutidas por [James et al.](https://arxiv.org/html/1502.03809v1). A metáfora da camisa dobrada representa proximidade por uma conexão; o desenho de uma superfície dobrada não cria uma dimensão extra no motor.

Esta etapa implementa o mecanismo como hipótese de simulação. GPS, firmware, fonte de energia, verificação da saída e criação física de uma fenda não estão implementados. A medição no aparelho permanece para a última etapa.

## Código e verificações

[Geodesia](../crates/portal-core/src/geodesy.rs), [plano/bocas](../crates/portal-core/src/network.rs), [ciclo e consumo](../crates/portal-core/src/simulation.rs), [GPU da saída](../crates/portal-desktop/src/network.wgsl) e [testes do domínio](../crates/portal-core/tests/network.rs). MathML: [41](matematica/41-navegacao-geodesica/README.md), [42](matematica/42-par-portais/README.md) e [43](matematica/43-energia-campo/README.md). Evidências no [resultado](resultado-rede.md).

Configuração e eventos continuam em schema 1, com campos opcionais novos e versão do motor 0.7.0. A verificação de replay recusa manifestos anteriores como nas entregas anteriores. Novo Snapshot inclui `energy_plan`, `portal_pair` e `field_ledger`; eventos registram energização, ligação e liberação. O CSV básico mantém suas 20 colunas.
