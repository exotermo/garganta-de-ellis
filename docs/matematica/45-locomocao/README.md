# 45 — Locomoção, gravidade e câmera humana

[MathML](equacoes.mml) · [Visualização](../index.xhtml#45-locomocao) · [Contrato](../../movimentacao-e-travessia.md)

`F` é a frente horizontal normalizada, `R=e_y×F` a direita, `u_F,u_R` entradas limitadas a [−1,1]. Normalizamos `u=(F u_F+R u_R)/max(1,‖F u_F+R u_R‖)`; a velocidade alvo é `s u` (m/s). `s` é caminhada ou corrida; agachamento usa metade da caminhada.

Por tick, `Δv_h=(v_target−v_h) min(1,a Δt/max(‖v_target−v_h‖,10⁻¹²))`. Assim, a mudança horizontal não excede `a Δt` e não ultrapassa o alvo. `a` é a aceleração de chão ou ar (m/s²). Soltar a entrada desacelera até zero segundo a mesma regra; não é arrasto aerodinâmico.

Salto atribui `v_y=J` uma vez quando há apoio e o corpo está em pé. Enquanto apoiado e sem salto, a velocidade vertical fica zero. Fora do apoio, `v_y=max(v_y−gΔt,−30)` (m/s), regra semi-implícita com limite de queda escolhido para o controle. O passo é subdividido em `N=max(1,ceil(‖v‖Δt/(0,2r)))`. Cada tentativa usa `Δp=vΔt/N`; colisões rejeitam componentes e permitem deslizar. O teste de cápsula não integra uma anatomia ou forças musculares.

A câmera fica em `p_eye=f+h_eye e_y`; `h_eye` depende da postura. Yaw gira no plano horizontal e pitch fica em [−1,5,1,5] rad para evitar alinhamento degenerado com a vertical. Não há balanço artificial da cabeça.

Exemplos: entrada diagonal (1,1) tem módulo 1 após normalização, preservando o limite de 1,5 m/s da caminhada. Em repouso, aceleração 10 m/s² e tick de 1/240 s permitem incremento máximo de `0,0416667 m/s`. A 3 m/s com raio 0,22 m, esse tick gera deslocamento de 0,0125 m e exige só um subpasso. Altura dos olhos de 1,62 m sobre pés no chão produz câmera em Y=1,62 m. O salto de 3,5 m/s é parâmetro de jogo, não medida de capacidade humana.

Código: [Player::step e Player::look](../../../crates/portal-core/src/player.rs). Testes verificam diagonal, corrida, chão, salto, teto, normalização do olhar, repetibilidade e entradas inválidas.
