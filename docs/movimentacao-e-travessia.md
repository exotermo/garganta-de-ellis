# Movimentação humana e travessia — 0.7.0

O desktop possui câmera em primeira pessoa e um controlador humano cinemático em Rust. A representação física é uma cápsula vertical: altura, raio, olhos, agachamento e massa são configuráveis. O personagem pode caminhar, correr, saltar, agachar, colidir com o cenário e atravessar o par nos dois sentidos. A saída mostra o mesmo mundo ocupado pelo personagem.

```bash
bash scripts/run.sh desktop --config config/network/traversal.toml --backend vulkan
```

Pressione **Enter** para carregar e disparar o dispositivo fixo, aguarde `STABLE` e caminhe até o portal. A carga inicial dura cerca de 2 s; abertura e voo acrescentam aproximadamente 1,6 s. **WASD** move, **Shift** corre, **Ctrl** agacha e **Espaço** salta. Clique direito captura/libera o mouse; as setas também orientam o olhar. **Esc** libera o mouse capturado; com o mouse livre, fecha a janela. **F12** salva a visão atual. Clique esquerdo também dispara. P pausa, R reinicia personagem e dispositivo, C fecha/cancela e Tab troca o destino quando o dispositivo está livre.

O dispositivo continua no emissor configurado: mover o personagem não transporta a arma nem altera automaticamente a mira do disparo. Os controles antigos continuam disponíveis nos perfis sem personagem. `--walk` ativa o personagem em outro perfil; o cenário precisa oferecer abertura, piso e espaço compatíveis. A referência CPU não implementa essa câmera e o desktop rejeita `--cpu-renderer` com personagem habilitado.

## Controle pelo mouse no PC

A versão 0.7.2 acrescenta `--mouse-controls`: segure o esquerdo para andar, arraste com o direito para olhar, use a roda para passos e clique a roda para disparar. Não captura o cursor. Consulte o [manual de desktop](controles-mouse.md).

## Acesso pelo celular ou RDP

A atualização 0.7.1 adiciona `--touch-controls` e o perfil `config/network/mobile.toml`. Botões clicáveis permitem caminhar, girar, disparar, saltar e agachar sem teclado ou captura de mouse. Consulte [instruções e limites](controles-mobile.md).

## Corpo configurável

| Campo em `[player]` | Padrão | Significado |
|---|---:|---|
| `enabled` | false | Ativa a movimentação no desktop |
| `spawn_feet_m` | (0, 0, −0,7) m | Posição inicial dos pés |
| `yaw_degrees` | 0° | Direção inicial; zero aponta para +Z |
| `height_m` / `radius_m` | 1,75 / 0,22 m | Cápsula com largura de 0,44 m |
| `eye_height_m` | 1,62 m | Altura da câmera em pé |
| `crouch_height_m` / `crouch_eye_height_m` | 1,05 / 0,94 m | Corpo e olhos agachados |
| `mass_kg` | 75 kg | Massa usada no registro da energia cinética |
| `walk_speed_m_s` / `run_speed_m_s` | 1,5 / 3 m/s | Velocidades horizontais alvo |
| `acceleration_m_s2` / `air_acceleration_m_s2` | 10 / 2 m/s² | Controle horizontal no chão/no ar |
| `jump_speed_m_s` | 3,5 m/s | Velocidade vertical inicial do salto |
| `mouse_sensitivity_rad` | 0,0025 rad/unidade | Sensibilidade do movimento relativo do mouse |

São parâmetros de projeto para um avatar de teste, **não médias antropométricas, medidas do usuário ou um modelo biomecânico validado**. Não há articulações, órgãos, deformação, marcha muscular ou avaliação de segurança humana. A massa não muda a velocidade de caminhada nem debita energia do dispositivo; apenas permite registrar `m‖v‖²/2` no instante da passagem.

Os valores são validados antes do uso. A criação do personagem rejeita spawn dentro de chão, caixa ou parede de âncora. Cabeça e ombros fazem parte do volume de colisão. Soltar Ctrl só permite levantar se a cápsula em pé estiver livre; segurar Espaço não repete saltos. Perder foco limpa teclas e libera o mouse.

## Movimento e colisões

`portal-core::player::Player` funciona sem janela e sem GPU. O desktop aplica o mesmo passo fixo do dispositivo (padrão 1/240 s). Entrada diagonal tem módulo limitado a 1, evitando corrida diagonal mais rápida. A velocidade horizontal aproxima a velocidade alvo com aceleração limitada; gravidade uniforme usa `earth.gravity_m_s2`, inclusive se o projétil estiver configurado com gravidade central. Queda é limitada a 30 m/s como regra de controle.

O apoio mantém velocidade vertical zero enquanto o corpo não salta; ao sair de um apoio, a gravidade atua a partir do tick seguinte.

O deslocamento é subdividido em segmentos de até 20% do raio. Contatos com caixas usam a distância entre o segmento vertical da cápsula e a AABB. Chão é um semiespaço; paredes de âncora finitas usam projeções conservadoras. Ao encontrar contato, o controlador tenta deslizar pelos eixos livres e zera componentes rejeitadas da velocidade. Essa solução limitada ao cenário atual não é um solver de corpos rígidos, um shape cast contínuo geral ou um sistema de escadas/rampas/plataformas móveis. Saltar permite chegar ao topo de caixas acessíveis.

## Condições de passagem

1. O par precisa existir, estar em `STABLE` e ter abertura completa. Abertura e colapso continuam visíveis, mas bloqueiam a passagem.
2. Cada boca precisa ser vertical (+Y como vertical do corpo) ou estar no chão, virada para cima (0.11.0). Portais inclinados, no teto ou num plano horizontal fora do chão são rejeitados com `unsupported_orientation`.
3. A distância entre bocas precisa ser pelo menos quatro raios do corpo, evitando pares sobrepostos no controlador.
4. Um retângulo que contém a projeção da cápsula, acrescido de 2 mm de margem, precisa caber na elipse dos dois lados. É conservador: pode rejeitar uma posição muito próxima da borda que uma cápsula exata conseguiria ocupar.
5. O volume mapeado e a região imediatamente além da saída precisam estar livres de chão e caixas. Um piso elevado em relação à boca é um obstáculo, sem ajuste automático da altura.

6. Sair por uma boca no chão é subir: o corpo só passa se a velocidade para dentro da boca de entrada satisfaz `v_n² ≥ 2gh` (5,86 m/s para 1,75 m). Senão a passagem é recusada com `too_slow_to_rise`, antes de entrar.

### Boca no chão (0.11.0)

Com `portal.surfaces="any"`, um tiro no chão abre a boca de entrada no piso, com o eixo longo na direção do tiro. Com o par estável, o chão deixa de segurar o corpo cuja pegada cabe na elipse:

- o corpo cai e cruza quando o centro passa pelo plano do chão, depois de cair `h/2`, a ~4,14 m/s;
- sai em pé pela outra boca, com a velocidade girada e o mesmo módulo;
- saindo de uma boca vertical, os pés ficam no chão;
- o olhar passa a seguir o novo movimento.

Enquanto a boca de entrada está fora da parede-alvo, a parede é um sólido comum.

Uma boca na face de uma caixa abre e absorve a película, mas o corpo não atravessa a caixa. A matemática está na [família 55](matematica/55-portal-superficies/README.md).

### Marca moldada ao terreno (0.12.0)

Com `portal.drape=true` (perfis do aparelho e `mobile`), o portal é a marca que o jato deixou na cena. A marca é a seção elíptica do jato projetada ao longo do tiro. Ela dobra da caixa para o chão, some atrás de sólidos e se alonga com a incidência. A caixa de teste, menor que a elipse, passa a aceitar o tiro.

- **Entrar.** Onde a marca está estável, qualquer face molhada deixa de ser sólida para o corpo cuja pegada inteira nela está molhada: a parede, o chão ou a face de uma caixa. O corpo cruza quando o centro passa pela face.
- **Sair.** O ponto de cruzamento, medido na seção do jato, dá o ponto de saída. Se o corpo não couber ali, ele desliza para o centro da saída. A velocidade gira pelo referencial da face, e o corpo continua em pé.
- **Voltar.** A linha do jato pelo ponto da saída acha a face de onde o corpo sai. Subir de uma face horizontal exige `v_n² ≥ 2gh` (`too_slow_to_rise`).
- **Corpo maior que a marca.** Se a marca molha a face mas não a pegada inteira, a passagem é recusada com `body_does_not_fit`.

Com vários portais abertos (`portal.max_open`), qualquer um deles atravessa; na volta por uma saída compartilhada, vale o mais novo. A matemática está na [família 57](matematica/57-portal-moldado/README.md). O perfil `traversal.toml` continua com a abertura plana.

As causas aparecem no HUD: `portal_inactive`, `body_does_not_fit`, `exit_blocked`, `unsupported_orientation`, `overlapping_mouths`, `too_slow_to_rise` ou contato sólido. As ondas da borda são artísticas; a elipse nominal é a geometria usada para passagem.

O cenário [traversal.toml](../config/network/traversal.toml) usa uma abertura de **1,40 × 2,80 m**, parede de 3,60 m e âncoras maiores. O centro vertical remoto foi alinhado ao impacto previsto desse disparo (`y ≈ 1,24939212427 m`), permitindo a volta sobre o mesmo chão. Se mudar balística, emissor ou mira, reavalie a altura das âncoras. A elipse de 0,90 × 1,90 m do perfil anterior fica elevada e não comporta esse corpo em pé junto ao chão; `--walk` não ignora essa restrição.

## Transformação e encerramento

A mudança de sinal da distância do centro corporal ao plano detecta a passagem entre subpassos. O código interpola a interseção, verifica os dois lados e aplica a transformação rígida já definida em [42 — Par de portais](matematica/42-par-portais/README.md). Posição, velocidade e direção do olhar mudam juntas. O restante do deslocamento também é transformado; um deslocamento de 2 mm no sentido de saída evita novo cruzamento por arredondamento.

O módulo da velocidade e a energia cinética são preservados **no mapeamento instantâneo**. A caminhada, gravidade e contatos continuam alterando a velocidade nos demais instantes. Isso não prova conservação da energia mecânica global entre altitudes nem calcula efeitos relativísticos sobre um corpo. O portal é uma ligação fictícia de coordenadas e não debita outra dose ou outro orçamento energético por travessia.

Cada passagem emite um registro `human_traversal` com tick, par, sentido, posições no plano, velocidades antes/depois e energia cinética. Se o portal fechar quando o corpo estiver no plano, o controlador tenta retirar a cápsula para um lado livre, começando pelo mais próximo. Essa é uma política de recuperação de jogo. Se os dois lados estiverem ocupados, não há corte do corpo nem teleporte arbitrário: o volume permanece bloqueado até existir espaço ou reinício do cenário.

## Câmera e renderização

A GPU recebe a pose dos olhos e desenha a parede de entrada e a âncora remota. O shader aplica a mesma transformação nos raios dos dois sentidos. Caixas, piso e dispositivo são a geometria compartilhada; o cenário de chegada usa caixas reais configuradas e o personagem colide com elas. A sala procedural interna da versão 0.6.0 foi substituída por essa consulta ao mundo. O buffer uniforme passou para **1.424 bytes**.

A consulta através da abertura usa uma única passagem. Portais vistos dentro de portais não abrem outra consulta; partículas do fluido não são reemitidas ou transportadas pelo controlador. Não há malha humana animada ou visão de terceira pessoa. O controlador usa `f64`; o shader usa `f32` e não implementa origem flutuante geográfica. O perfil de caminhada usa distâncias locais em metros, sem pretensão de precisão visual planetária.

Desde a versão **0.7.3**, cada boca é **unilateral**, por escolha do usuário em 2026-10-18. A frente (lado para onde aponta a normal) mostra o destino, a garganta e a distorção externa, e permite a passagem. Quem atravessa sai pela frente da outra boca e pode virar e voltar imediatamente, mesmo com parte da cápsula ainda junto ao plano. O verso mostra a parede comum e bloqueia o corpo como sólido (`back_face`), sem teleporte; a regra vale para entrada e saída e para abertura, estabilidade e colapso. A correção anterior de 2026-10-18, que protege o interior contra dobras da distorção externa, continua aplicada. [Registro da mudança](pesquisa/unilateral-2026-10-18/README.md).

## Reprodução sem janela

```bash
bash scripts/run.sh desktop --walk-demo \
  --config config/network/traversal.toml --backend vulkan --fallback \
  --no-optics --output output/gpu/travessia-demo
```

Escolha uma pasta nova. A opção `--fallback` solicita um adaptador de software para diagnóstico; omita-a para usar a seleção normal. O roteiro carrega o dispositivo, caminha, atravessa, gira 180°, volta e para. Exporta PNGs, `report.json` com configuração/estado e `movement.json` com entrada e pose por tick. Os tempos de cada quadro estão no relatório; a sequência inclui amostras adicionais perto da passagem, sem velocidade de vídeo uniforme.

O manifesto de replay do CLI continua cobrindo o dispositivo. A trilha de movimento é separada e o CLI ainda não possui um comando para importá-la; os testes repetem diretamente as mesmas entradas do controlador. Consulte [resultados executados](resultado-travessia.md), [fontes verificadas](pesquisa/travessia/fontes.md) e as famílias [44](matematica/44-corpo-humano/README.md), [45](matematica/45-locomocao/README.md) e [46](matematica/46-travessia-corporal/README.md).
