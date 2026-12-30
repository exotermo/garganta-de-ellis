# 55 — Portal em qualquer superfície e travessia pelo chão

**Categoria:** regra de projeto (hipótese), introduzida na 0.11.0. [MathML](equacoes.mml) · [visualizar](../index.xhtml#55-portal-superficies).

Até a 0.10.0, só a parede-alvo aceitava a abertura. Um tiro no chão ou numa caixa terminava em `ground_impact` ou `obstacle_impact`. Com `portal.surfaces="any"` (perfis do aparelho e da rede), o chão e as faces das caixas também aceitam a abertura. O `Config` padrão continua com `target_wall`.

A família trata de três pontos:

- como a abertura se orienta e se encaixa na face atingida;
- como o corpo atravessa uma boca no chão;
- a condição para sair por uma boca no chão.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `n` | normal da face, para fora | — |
| `u` | eixo longo (altura) da abertura | — |
| `r` | eixo curto, `r = u × n` | — |
| `d` | direção do tiro | — |
| `a`, `b` | semieixos da abertura (metade de `portal.width_m` e `portal.height_m`) | m |
| `m` | `portal.anchor_margin_m` | m |
| `Δ` | marca menos centro, nas coordenadas `(r, u)` | m |
| `s` | passo da busca do centro, `SEARCH_STEP_M = 0,02` | m |
| `v_n` | velocidade do corpo para dentro da boca de entrada | m/s |
| `g` | `earth.gravity_m_s2` | m/s² |
| `h` | altura do corpo (`player.height_m`, ou agachado) | m |

## Regra

1. **Orientação.**
   - Numa face vertical (parede-alvo ou lado de caixa), `u` é a vertical do mundo.
   - Numa face horizontal (chão ou topo de caixa), `u` é a direção horizontal do tiro, `u = (d_x, 0, d_z)/|(d_x, 0, d_z)|`. A fenda e a elipse ficam alongadas no sentido em que o fluido chegou.
2. **Encaixe.**
   - A parede-alvo segue exatamente a [família 52](../52-ancoragem-borda/README.md).
   - Nas outras faces, a elipse precisa ficar dentro da face (caixas) e sem tocar os sólidos apoiados nela. No chão, esses sólidos são as pegadas das caixas e a base da parede.
   - O teste é exato: a transformação afim `(x, y) ↦ ((x − c_x)/a, (y − c_y)/b)` leva a elipse ao círculo unitário. Cada aresta do polígono deve ficar a distância `≥ 1` da origem, e o centro deve estar dentro da face.
3. **Deslizar** (`slide_to_fit`).
   - Se a abertura não cabe centrada na marca, procura-se o centro mais próximo que caiba, numa grade de passo `s`, entre os que mantêm a marca dentro da elipse reduzida: `(Δx/(a−m))² + (Δy/(b−m))² ≤ 1`.
   - Sem centro possível, o resultado é `surface_too_small`.
4. **Queda pela boca no chão.**
   - Com o par estável, o chão não segura o corpo cuja pegada cabe na elipse (o mesmo teste conservador de `body_fits`).
   - O corpo cai, cruza o plano quando o centro passa por ele e sai pela outra boca, sempre em pé.
   - O mapeamento rígido das bocas gira a velocidade e preserva o módulo.
   - Saindo do chão por uma boca vertical, os pés ficam no chão.
5. **Saída por uma boca no chão.**
   - Sair do chão é subir. O corpo só passa se `v_n² ≥ 2 g h`, a energia para erguer o próprio corpo.
   - Se não, a passagem é recusada com `too_slow_to_rise`, antes de o corpo entrar na boca.
   - Um corpo que já se afasta da boca (ou está parado) não é testado, porque não vai cruzá-la.
6. **Parede sem a boca.** Com a boca de entrada fora da parede-alvo, a parede é um sólido comum.

## Hipóteses e limites

- A regra é do projeto, não da física: o campo é fictício.
- Só faces planas. Uma abertura dobrada sobre duas faces de uma quina, ou numa face inclinada, não é modelada.
- A travessia do corpo vale para a parede-alvo e para bocas no chão. Uma boca na face de uma caixa abre, mostra a garganta e absorve a película, mas o corpo não atravessa a caixa, porque a colisão dela continua sólida.
- A busca em grade dá o centro mais próximo com resolução de 2 cm. Isso basta para o encaixe visual e para o jogo, não é uma otimização exata.
- A condição de subida despreza o arrasto e o tamanho finito da boca. Seu papel é impedir que o corpo saia sem altura e caia de novo no portal.

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): abertura de 1,40 × 2,80 m (`a = 0,7 m`, `b = 1,4 m`), `m = 0,10 m`, parede com a base em `z = 4 m`. Perfil [traversal.toml](../../../config/network/traversal.toml): corpo de 1,75 m.

- **Chão perto da parede.**
  - Marca em `z = 3,0 m`, tiro na direção `+z`, então `u = (0, 0, 1)`.
  - Centrada, a elipse iria até `z = 4,4 m`, dentro da parede. O centro desliza para `z = 2,6 m`, e `Δ = 0,4 m`.
  - Como `(0,4/1,3)² = 0,094675 ≤ 1`, o portal abre.
  - Com a marca em `z = 3,95 m`, `Δ` seria `1,35 m`. Como `(1,35/1,3)² = 1,0784 > 1`, o resultado é `surface_too_small`.
- **Face de caixa.**
  - Face de 6 m de largura e marca a 0,5 m da borda.
  - O centro desliza 0,2 m para dentro: `(0,2/0,6)² = 0,11111`.
- **Queda.**
  - O corpo cruza quando o centro chega ao chão, depois de cair `h/2 = 0,875 m`.
  - Então `v = √(2 g · 0,875) = 4,1427 m/s`, e ele sai horizontalmente pela outra boca com essa velocidade.
- **Volta.**
  - Para sair pela boca no chão, `v_n ≥ √(2 g h) = √(2 · 9,80665 · 1,75) = 5,8586 m/s`.
  - A 3 m/s (corrida) a passagem é recusada. A 7 m/s ela é aceita.

## Código e testes

Código:

- `opening::{accepts, frame, opening}` em [opening.rs](../../../crates/portal-core/src/opening.rs);
- `predict_impact_at` em [ballistics.rs](../../../crates/portal-core/src/physics/ballistics.rs);
- uso em [firing.rs](../../../crates/portal-core/src/firing.rs), [simulation.rs](../../../crates/portal-core/src/simulation.rs) e [handheld.rs](../../../crates/portal-core/src/handheld.rs);
- travessia (`floor_open`, `map_body`, `TooSlowToRise`) em [player.rs](../../../crates/portal-core/src/player.rs);
- base da boca nos shaders: `entry_right`, `entry_up` e `entry_normal` em [effects.rs](../../../crates/portal-desktop/src/effects.rs) e nos `.wgsl`;
- absorção da película pela boca em qualquer face em [liquid.rs](../../../crates/portal-render/src/liquid.rs).

Testes:

- [anchor.rs](../../../crates/portal-core/tests/anchor.rs): padrão só na parede; chão com eixo do tiro e deslize; face de caixa; tiro no chão de ponta a ponta;
- [player.rs](../../../crates/portal-core/tests/player.rs): queda pelo chão; volta recusada e aceita; parede sólida com a boca no chão;
- [gpu.rs](../../../crates/portal-desktop/src/gpu.rs): `a_floor_portal_is_drawn_in_the_ground_along_the_mouth_basis` (ignorado, exige adaptador Vulkan).
