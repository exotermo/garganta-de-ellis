# 49 — Dispositivo na mão: pose, telêmetro, ajuste de tiro e navegação

[MathML](equacoes.mml) · [Visualização](../index.xhtml#49-dispositivo-mao) · [Contrato](../../dispositivo-mao.md)

Consultas puras sobre a geometria virtual conhecida. Não há ruído de sensor, driver de hardware nem calibração medida.

## Pose na mão

`F` é o olhar unitário, `U` a vertical da câmera, `R=U×F/‖U×F‖` a direita e `U_v=F×R` a vertical ortogonal. É a mesma base da câmera do jogador e da GPU. O bocal fica em `p_m=p_olho+g_x R+g_y U_v+g_z F`, com o deslocamento de pegada `g` em metros (`handheld.grip_offset_m`).

A visada **converge** no ponto sólido sob a cruz da tela: `s=(P_mira−p_m)/‖P_mira−p_m‖`. Isso elimina a paralaxe entre olho e bocal. Sem superfície dentro do alcance, a visada fica paralela ao olhar.

## Telêmetro multizona

São `n×n` raios num campo de visão total `2α`, como um sensor ToF multizona. Para a linha `i` e a coluna `j`, `d_ij=s+u_j tanα r_s+v_i tanα u_s`, com `u_j=(2j+1)/n−1` e `v_i=1−(2i+1)/n`. Cada raio usa a consulta de alcance da [família 29](../29-distancia-solidos/README.md). Leituras além de `rangefinder_max_m` são descartadas.

O scan informa:
- a menor distância;
- se todas as zonas veem a parede alvo;
- se a elipse do portal cabe na parede em volta do alvo;
- se um corpo em pé no chão cabe na abertura, pela regra da cápsula das famílias [44](../44-corpo-humano/README.md) e [46](../46-travessia-corporal/README.md).

## Nivelamento com a saída

Com a rede ativa e `level_with_exit=true`, o alvo desejado é o ponto mirado `P` deslocado ao longo da vertical da parede `e_up` até a altura do centro da saída: `T=P+e_up(y_saída−P_y)/e_up,y`.

O motivo é a travessia. A transformação rígida da [família 42](../42-par-portais/README.md) preserva a altura relativa ao centro da boca. Com os dois centros na mesma altura, o corpo sai sobre o mesmo piso e consegue voltar. Mirando na altura dos olhos (1,62 m), uma abertura de 1,40 × 2,80 m teria a borda inferior a 0,22 m do chão, e o corpo de 1,75 m não caberia. É uma regra de projeto do aparelho, não uma propriedade física da fenda.

## Ajuste de tiro (elevação e azimute)

A direção de lançamento é `d(θ,φ)=R_y(φ)(s cosθ+l sinθ)`, com `l=(e_y−s s_y)/‖e_y−s s_y‖` e `R_y` a rotação em torno de +Y. Elevação positiva sobe e azimute positivo vai para a direita.

O erro `e(x)` é a diferença entre o impacto previsto `I` e o alvo `T`, projetada nos eixos da parede (`e_r`, `e_up`). O impacto vem da integração RK4 com arrasto e vento da [família 06](../06-balistica-rk4/README.md), até cruzar o plano da parede, com refino da [família 08](../08-impacto-plano/README.md).

O método de Newton atualiza `x_{k+1}=x_k−J⁻¹e(x_k)`. O jacobiano usa diferenças progressivas com `h=10⁻⁵ rad`. São no máximo 12 iterações, até `‖e‖ ≤ tolerance_m`. Ângulos acima de `max_correction_degrees` são limitados, e a solução é marcada como não convergida.

O chute inicial é `θ_0=asin(Δ_y/D)−asin(s_y)+atan(g t_0²/(2D))`, com `t_0=D/v`. São o ângulo até o alvo nivelado mais a queda sem arrasto.

A busca ignora obstáculos. A previsão completa (`firing::assess`) é avaliada à parte e aparece na tela como aviso ou bloqueio.

## Navegação

A distância até a âncora de saída é `‖c_saída−p_m‖`. O rumo horizontal é `β=wrap(atan2(Δ_x,Δ_z)−atan2(s_x,s_z))` em (−π, π], positivo à direita. A diferença de altura é `Δ_y`.

## Modelo 3D e tela superior (0.8.1, só visual)

O desktop desenha a arma por traçado de raios contra caixas orientadas: cano quadrado, câmara de carga transparente, corpo, trilho inferior, empunhadura inclinada 15° para trás com tampa do CO₂, guarda-mato e gatilho. As medidas estão em [scene.wgsl](../../../crates/portal-desktop/src/scene.wgsl). Nada disso entra na física; o núcleo continua usando só o bocal e a direção do cano.

- **Referencial da arma.** `F_d` é a direção de lançamento corrigida, `R_d=normalize(Y×F_d)` e `U_d=F_d×R_d`. Depende só do cano e da vertical do mundo, não da câmera, então a mesma arma aparece na visão em primeira pessoa e na câmera de inspeção.
- **Tela.** A carcaça fica sobre a traseira do corpo, inclinada 32° para a frente da vertical. Os eixos são `a_t=normalize(0,85 U_d+0,53 F_d)` (ao longo da tela) e `n_t=normalize(0,53 U_d−0,85 F_d)` (normal, voltada para o atirador). A face visível tem `2h=0,074 m`. Para um ponto `p` da face, `q=p−c_t`, `u=1/2+q·R_d/(2h)` e `v=1/2−q·a_t/(2h)`, sem espelhamento.
- **Nível de mip.** O tamanho de um pixel da janela sobre a tela é `Δ=2t/(f H σ max(|d·n_t|; 0,2))`. Aqui `t` é a distância ao longo do raio, `f=1/tan(fov_y/2)`, `H` a altura em pixels, `σ` a fração da cena (painel por toque) e `d` o raio. O nível é `λ=clamp(log₂ max(Δ N/(2h); 1); 0; L)`, com `N=display_px` e `L` o último nível da cadeia. A cadeia é gerada na CPU por média 2×2. O nível é calculado sem derivadas de tela, porque a amostragem acontece em fluxo de controle divergente.

## Exemplos

- **Pose:** olhos em `(0; 1,62; 0)` olhando +Z, com pegada `(0,10; −0,14; 0,62)` m, põem o bocal em `(0,10; 1,48; 0,62)`. Olhando +X, a direita é −Z, e o bocal fica em `z=−0,10`.
- **Chute inicial:** alvo a 4 m na horizontal, a 40 m/s, sem nivelar. `t_0=0,1 s` e `θ_0=atan(9,80665·0,01/8)=0,0122577 rad` (0,70°).
- **Solução convergida, perfil CO₂:** de `(0,2; 1,42; 0,55)` mirando `(−0,3; 1,6; 4)`, o alvo nivelado fica em `y=1,24939 m`. A elevação resulta negativa, porque o aparelho baixa o tiro. A CLI imprime o valor.
- **Tela:** `2h=0,074 m`, `N=300`, `t=0,36 m`, `fov_y=60°` (`f=1,7320508`), `H=640`, `σ=1` e `|d·n_t|=0,8`. Então `Δ=0,00081190 m`, cerca de 3,29 texels por pixel, e `λ=1,7187`. O texto da tela de 300 px chega reduzido a uma tela de ~91 px de lado, e a sobreposição `H` continua sendo a leitura detalhada.
- **Rumo:** BETA em `(12; 1,25; 12)`, visto de `(0; 1,3; 0)` com visada +Z, fica a `β=atan2(12; 12)=45°`, à direita.

## Código e testes

Código visual: `device_hit`, `screen_axes` e `screen_housing` em [scene.wgsl](../../../crates/portal-desktop/src/scene.wgsl); `screen_color` e `charge_color` em [composite.wgsl](../../../crates/portal-desktop/src/composite.wgsl); `Effects::set_device_screen` e `inspection_camera` em [effects.rs](../../../crates/portal-desktop/src/effects.rs).

Código: [handheld.rs](../../../crates/portal-core/src/handheld.rs) (`grip_pose`, `scan`, `desired_target`, `solve`, `navigation`) e `Simulation::refresh_device`, chamado pelo comando `aim` e após cada disparo.

Testes em [handheld.rs](../../../crates/portal-core/tests/handheld.rs):
- pegada e convergência da visada;
- solução com queda e com vento lateral, verificada pela previsão completa;
- impacto no ponto mirado;
- mira inválida ou fora da parede;
- perfis estáticos inalterados;
- rumo;
- passagem ponta a ponta partindo da mão.
