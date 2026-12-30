# Dispositivo na mão (0.8.0, modelo 3D em 0.8.1)

O aparelho deixou de ficar preso a um emissor fixo. Agora acompanha a câmera em primeira pessoa e mira no que está sob a cruz da tela. Uma tela de 300×300 px mostra telêmetro, ajuste de tiro, energia real do disparo, carga fictícia do campo e navegação.

A propulsão pode ser **CO₂ regulado** ou **mola/pistão estilo airsoft**. A velocidade fixa histórica continua disponível.

## Uso

```bash
# Desktop com o aparelho na mão (CO₂), mouse e janela
bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan

# Mesmo aparelho com mola
bash scripts/run.sh desktop --config config/handheld/spring.toml --mouse-controls --backend vulkan

# Qualquer perfil com o aparelho na mão (liga também a caminhada)
bash scripts/run.sh desktop --config config/network/traversal.toml --handheld --backend vulkan
```

| Ação | Entrada |
|---|---|
| Mirar | Olhar com o mouse (arrasto do botão direito no modo mouse) ou com as setas |
| Disparar | Clique do meio, Enter ou o botão DISPARAR do painel por toque |
| Mostrar/ocultar a cópia ampliada da tela no canto | `H` |
| Câmera de inspeção da arma (liga/desliga) | `I` |
| Trocar destino | `Tab` (ou o botão do painel) |

Os modos teclado, mouse e toque continuam iguais. Mouse/RDP não exige captura do cursor.

### Cálculo pela CLI

```bash
bash scripts/run.sh aim --config config/handheld/co2.toml \
  --from 0.16,1.47,-0.15 --to 0,1.62,4 --destination 1 --display output/aparelho.png
```

`aim` imprime JSON com:
- pose e leitura do telêmetro;
- scan multizona;
- solução de tiro: elevação, azimute, voo, impacto e erro;
- energia real do disparo e massa de CO₂;
- rumo até a saída;
- plano fictício do campo;
- avaliação de disparo do ambiente.

Não consome fluido, carga ou gás. `--display` salva a tela do aparelho. `--sight x,y,z` substitui `--to`. Coordenadas negativas são aceitas, por exemplo `--to -0.3,1.6,4`.

## Modelo 3D (0.8.1)

A arma é desenhada na GPU, por traçado de raios contra caixas orientadas, sem malha importada:

| Peça | Material | Medida aproximada |
|---|---|---|
| Cano quadrado e anel da boca | metal | 3,4 cm de lado, 13 cm |
| Câmara de carga entre duas placas | vidro com o fluido e as fases animadas | 7,2 × 6,8 × 10,4 cm |
| Corpo traseiro e trilho inferior | polímero | 8,4 × 8 × 13 cm |
| Empunhadura de pistola, inclinada 15° para trás, com tampa do CO₂ | polímero e metal | 5,4 × 6,6 × 13,6 cm |
| Guarda-mato e gatilho | polímero e metal | — |
| Tela superior, inclinada 32° para a frente da vertical, voltada ao atirador | carcaça de polímero e tela emissiva | 7,4 cm de face visível |

A arma toda tem cerca de 37 cm, da boca à traseira. O bocal continua sendo o ponto físico do disparo (`emitter_m`); o desenho fica atrás dele, alinhado ao cano corrigido.

A tela superior é a mesma imagem 300×300 da CLI (`aim --display`) e da cópia no canto. A cada quadro, o desktop envia essa imagem para uma textura com mipmaps. Quadros iguais não são reenviados. A orientação da arma depende só do cano e da vertical do mundo, então ela é igual na primeira pessoa e na câmera de inspeção. Os cálculos de mapeamento estão na [família 49](matematica/49-dispositivo-mao/README.md#modelo-3d-e-tela-superior-081-só-visual).

A pegada padrão passou de `(0,16; −0,15; 0,55)` para `(0,10; −0,14; 0,62)` m, para a tela superior caber inteira na visão em primeira pessoa ([quadro](pesquisa/modelo-arma-2026-10-18/960x640/device-hand.png)). A câmera `I` mostra a arma de fora ([quadro](pesquisa/modelo-arma-2026-10-18/960x640/device-inspect.png)). Ela não move o jogador nem muda a mira: o `Aim` continua saindo dos olhos.

## O que a tela mostra

| Bloco | Conteúdo |
|---|---|
| Telêmetro | Distância e classe da superfície na visada (parede alvo, chão, obstáculo); grade 4×4 de zonas, quente = perto; `PORTAL CABE`, `PORTAL AJUSTADO` (cabe depois de deslizar na face), `CORPO PASSA`. Com `portal.surfaces="any"`: `NAO CABE AQUI` (face aceita, mas a abertura não cabe) e `SUPERFICIE RECUSADA` (fora da parede); com `target_wall`, `NAO E PAREDE`. Com `portal.drape=true` toda face fora da parede externa aceita a marca (família 57) |
| Ajuste | Retículo com o desvio entre visada e cano; `EL`/`AZ` em graus, tempo de voo, erro residual, `TRAVADO`; `NIVEL SAIDA` quando o alvo foi nivelado |
| Disparo real | Pressão e massa de CO₂ (ou energia da mola), velocidade, energia cinética, recuo, cargas de gás restantes |
| Fluido e campo | Fluido restante e carga do campo **fictício**, separados da energia real |
| Navegação | Destino, distância, rumo (positivo à direita), diferença de altura e seta |
| Status | `PRONTO`, `AVISO`/`BLOQ` com o primeiro motivo, ou o estado atual |

## Regras implementadas

- **Pose.** O bocal fica em `handheld.grip_offset_m`, no referencial da câmera. A visada converge no ponto sólido sob a cruz, sem paralaxe.
- **Comando `Aim`.** O desktop envia `Command::Aim { emitter_m, sight }` a cada quadro em que a pose muda. Uma pose inválida é recusada com `invalid_aim`: abaixo do chão, sobre o plano da parede ou com direção nula. Cenários da CLI também aceitam `{"type":"aim","emitter_m":{…},"sight":{…}}`, e o replay reproduz a mira.
- **Ajuste automático.** Com `auto_correction=true`, o núcleo resolve elevação e azimute para o impacto cair no alvo, considerando gravidade, arrasto e vento. O cano dispara nessa direção, e o telêmetro continua na visada.
- **Nivelamento com a saída.** Com `level_with_exit=true` e rede ativa, o alvo desce ou sobe até a altura do centro da boca de saída. Assim o piso é contínuo e o corpo atravessa e volta. Sem isso, mirar na altura dos olhos deixaria a borda inferior do portal a 0,22 m do chão, e o corpo não caberia.
- **Propulsão.** Os modos `co2` e `spring` derivam `fluid.muzzle_speed_m_s` do modelo físico. O CO₂ é debitado a cada disparo (evento `propellant_used`). Abaixo de `min_gauge_pa`, o disparo é recusado com `propellant_depleted`.
- **Energia.** A energia real do disparo (dezenas de joules) não se mistura com o orçamento fictício do campo (megajoules).
- **Abertura ajustada perto das bordas (0.10.0).** Com `portal.slide_to_fit=true` (ligado nos perfis do aparelho), uma marca perto da borda não bloqueia mais o disparo. O centro da abertura desliza para dentro da parede, e a marca de fluido continua dentro da abertura, a pelo menos `portal.anchor_margin_m` (0,10 m) da borda. Só uma marca muito perto de uma quina, ou uma parede menor que a abertura, ainda dá `surface_too_small`. É uma regra de projeto: [família 52](matematica/52-ancoragem-borda/README.md).
- **Dose e gel (0.11.0).** O perfil de CO₂ dispara 30 ml de um gel com tensão de escoamento (reservatório de 240 ml, 8 doses). Isso dá 27,1 J por dose e 20 cargas por cartucho. O jato se quebra em gotas e respinga no alvo ([família 53](matematica/53-jato-respingo/README.md)).
- **Nuvem de CO₂ (0.10.0, visual).** O gás de cada disparo, ~0,64 g ou ~350 ml expandido ao ar desde a 0.11.0, forma na boca do cano uma névoa de condensação que cresce e some em ~0,3 s ([família 47](matematica/47-propulsao-co2/README.md)).

## Configuração

```toml
[propulsion]
kind="co2"               # "fixed" (padrão), "co2" ou "spring"
cartridge_g=12.0
cartridge_volume_ml=16.0
regulator_gauge_pa=1.0e6
discharge_coefficient=0.95
dead_volume_ml=2.0
min_gauge_pa=1.0e5
spring_rate_n_m=9000.0
spring_compression_m=0.08
spring_efficiency=0.5
device_mass_kg=1.2

[handheld]
enabled=true
grip_offset_m={x=0.10,y=-0.14,z=0.62}
auto_correction=true
level_with_exit=true
max_correction_degrees=20.0
tolerance_m=0.002
rangefinder_max_m=40.0
scan_zones=4
scan_fov_degrees=12.0
display_px=300
```

Perfis sem essas seções mantêm o comportamento anterior: emissor e mira configurados, velocidade fixa, sem scan e sem solução de tiro.

## Limites

- Sensores ideais sobre geometria conhecida, sem ruído, resolução, refletividade ou tempo de resposta. O "telêmetro" consulta a cena virtual.
- CO₂ isotérmico e gás ideal, sem resfriamento por disparos rápidos. A mola é linear com eficiência escolhida. Nada disso foi medido ([47](matematica/47-propulsao-co2/README.md), [48](matematica/48-propulsao-mola/README.md)).
- A busca do ajuste ignora obstáculos. A avaliação completa aparece como aviso ou bloqueio.
- O portal só abre na parede alvo configurada; outras superfícies são detectadas, mas não aceitas.
- A arma não é animada nem reage ao recuo. O recuo é só calculado e mostrado. Não há mão nem braço desenhados.
- O modelo 3D é visual. Não tem colisão, não projeta sombra além da mancha de contato no chão e não aparece no renderizador de referência da CPU (`--cpu-renderer`).
- Na visão em primeira pessoa, a tela da arma fica com cerca de 90 px de lado numa janela de 640 px de altura. A leitura detalhada continua na cópia do canto (`H`).
- A tela é uma imagem na janela. Não é um display físico de 300×300, e não houve teste com hardware.
- O portal, o campo e a distorção continuam hipóteses de projeto, não previsão de criação de wormholes.

Equações: [49 — Dispositivo na mão](matematica/49-dispositivo-mao/README.md). Resultados: [dispositivo (0.8.0)](pesquisa/dispositivo-mao-2026-10-18/README.md) e [modelo 3D (0.8.1)](pesquisa/modelo-arma-2026-10-18/README.md).
